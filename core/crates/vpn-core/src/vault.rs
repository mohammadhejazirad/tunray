// SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
// Copyright 2026 Mahan Imanian. See LICENSE.

//! The only file besides encrypted stores is a Secret Service item reference.
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::{
    aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey},
    rand::{SecureRandom, SystemRandom},
};
use std::{
    fs,
    io::{self, Write},
    path::Path,
    sync::OnceLock,
};

const PREFIX: &[u8] = b"TunRay-v1\0";
#[derive(Default)]
pub struct Vault(OnceLock<LessSafeKey>);

fn failure() -> io::Error {
    io::Error::other("Protected storage unavailable. Unlock Secret Service and restart TunRay. Keep the original key reference.")
}

fn key(raw: &[u8]) -> io::Result<LessSafeKey> {
    UnboundKey::new(&AES_256_GCM, raw).map(LessSafeKey::new).map_err(|_| failure())
}

impl Vault {
    // Called with the store mutex held. Only create a key for a new store.
    fn get(&self, dir: &Path, create: bool) -> io::Result<&LessSafeKey> {
        if let Some(k) = self.0.get() {
            return Ok(k);
        }
        let path = dir.join("keyring.ref");
        let raw = match fs::read_to_string(&path) {
            Ok(id) => STANDARD.decode(crate::secret::unprotect(&id).map_err(|_| failure())?).map_err(|_| failure())?,
            Err(e) if create && e.kind() == io::ErrorKind::NotFound => {
                for stem in ["profiles", "subscriptions"] {
                    for ext in ["json", "bak", "tmp"] {
                        let candidate = dir.join(format!("{stem}.{ext}"));
                        if candidate.try_exists()? && (!dir.join(".migrating").is_file() || fs::read(&candidate)?.starts_with(PREFIX)) {
                            return Err(failure());
                        }
                    }
                }
                let mut raw = vec![0; 32];
                SystemRandom::new().fill(&mut raw).map_err(|_| failure())?;
                let id = crate::secret::protect(&STANDARD.encode(&raw)).map_err(|_| failure())?;
                let mut f = fs::File::create_new(path)?;
                f.write_all(id.as_bytes())?;
                f.sync_all()?;
                fs::File::open(dir)?.sync_all()?;
                raw
            }
            _ => return Err(failure()),
        };
        let _ = self.0.set(key(&raw)?);
        self.0.get().ok_or_else(failure)
    }

    /// One-time conversion of the initial Linux preview's JSON stores.
    /// The daemon holds its instance lock. Never replace a file before a
    /// separate keyring lookup has successfully opened its encrypted copy.
    pub fn migrate(dir: &Path) -> io::Result<()> {
        let marker = dir.join(".migrating");
        if dir.join("keyring.ref").try_exists()? && !marker.try_exists()? {
            return Ok(());
        }
        let mut files = Vec::new();
        for stem in ["profiles", "subscriptions"] {
            for ext in ["json", "bak", "tmp"] {
                let path = dir.join(format!("{stem}.{ext}"));
                if !path.try_exists()? {
                    continue;
                }
                if !path.symlink_metadata()?.is_file() {
                    return Err(failure());
                }
                let bytes = fs::read(&path)?;
                if bytes.starts_with(PREFIX) {
                    continue;
                }
                if !serde_json::from_slice::<serde_json::Value>(&bytes).is_ok_and(|v| v.is_array()) {
                    return Err(failure());
                }
                files.push((path, format!("{stem}.json"), bytes));
            }
        }
        if files.is_empty() {
            return Ok(());
        }
        if !marker.try_exists()? {
            fs::File::create_new(&marker)?.sync_all()?;
        }
        let vault = Self::default();
        let verify = Self::default();
        for (path, name, plain) in files {
            let sealed = vault.seal(dir, &name, &plain)?;
            if verify.open(dir, &name, &sealed)? != plain {
                return Err(failure());
            }
            let tmp = dir.join(format!(".migration-{}", std::process::id()));
            let mut out = fs::File::create_new(&tmp)?;
            out.write_all(&sealed)?;
            out.sync_all()?;
            fs::rename(tmp, path)?;
            fs::File::open(dir)?.sync_all()?;
        }
        fs::remove_file(marker)
    }

    pub fn seal(&self, dir: &Path, name: &str, bytes: &[u8]) -> io::Result<Vec<u8>> {
        let mut nonce = [0; 12];
        SystemRandom::new().fill(&mut nonce).map_err(|_| failure())?;
        let mut body = bytes.to_vec();
        self.get(dir, true)?.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::from(name.as_bytes()), &mut body).map_err(|_| failure())?;
        Ok([PREFIX, &nonce, &body].concat())
    }

    pub fn open(&self, dir: &Path, name: &str, bytes: &[u8]) -> io::Result<Vec<u8>> {
        let (nonce, body) = bytes.strip_prefix(PREFIX).and_then(|b| b.split_first_chunk::<12>()).ok_or_else(failure)?;
        let mut data = body.to_vec();
        let plain = self.get(dir, false)?.open_in_place(Nonce::assume_unique_for_key(*nonce), Aad::from(name.as_bytes()), &mut data).map_err(|_| failure())?;
        Ok(plain.to_vec())
    }
}

#[cfg(test)]
#[test]
fn round_trip_binds_file_and_detects_corruption() {
    let vault = Vault(OnceLock::from(key(&[42; 32]).unwrap()));
    let dir = Path::new(".");
    let mut blob = vault.seal(dir, "profiles.json", b"example").unwrap();
    assert_eq!(vault.open(dir, "profiles.json", &blob).unwrap(), b"example");
    assert!(vault.open(dir, "subscriptions.json", &blob).is_err());
    *blob.last_mut().unwrap() ^= 1;
    assert!(vault.open(dir, "profiles.json", &blob).is_err());
    assert!(vault.open(dir, "profiles.json", b"plain").is_err());
}

// SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
// Copyright 2026 Mahan Imanian. See LICENSE.
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt},
    path::PathBuf,
};
use tokio::net::{UnixListener, UnixStream};

pub fn uid() -> u32 {
    // SAFETY: geteuid has no preconditions.
    unsafe { libc::geteuid() }
}

fn socket() -> io::Result<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()).ok_or_else(|| io::Error::other("Missing absolute XDG_RUNTIME_DIR"))?;
    let dir = base.join("tunray");
    for path in [&base, &dir] {
        if path == &dir {
            match fs::DirBuilder::new().mode(0o700).create(path) {
                Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
                _ => {}
            }
        }
        let m = fs::symlink_metadata(path)?;
        if !m.is_dir() || m.uid() != uid() || m.mode() & 0o077 != 0 || uid() == 0 {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "TunRay needs a private runtime directory and a non-root session"));
        }
    }
    Ok(dir.join("engine.sock"))
}

pub struct Listener {
    inner: UnixListener,
    path: PathBuf,
    _lock: fs::File,
}
impl Listener {
    pub fn bind() -> io::Result<Self> {
        let path = socket()?;
        let lock = fs::File::open(path.parent().unwrap())?;
        lock.try_lock()?;
        if let Ok(meta) = fs::symlink_metadata(&path) {
            if !meta.file_type().is_socket() || meta.uid() != uid() {
                return Err(io::Error::other("Unexpected engine socket file"));
            }
            match std::os::unix::net::UnixStream::connect(&path) {
                Err(e) if e.kind() == io::ErrorKind::ConnectionRefused => fs::remove_file(&path)?,
                _ => return Err(io::Error::new(io::ErrorKind::AddrInUse, "Engine already active")),
            }
        }
        let inner = UnixListener::bind(&path)?;
        Ok(Self { inner, path, _lock: lock })
    }
    pub async fn accept(&self) -> io::Result<UnixStream> {
        check(self.inner.accept().await?.0)
    }
}
impl Drop for Listener {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
fn check(stream: UnixStream) -> io::Result<UnixStream> {
    if stream.peer_cred()?.uid() != uid() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(stream)
}
pub async fn connect() -> io::Result<UnixStream> {
    check(UnixStream::connect(socket()?).await?)
}

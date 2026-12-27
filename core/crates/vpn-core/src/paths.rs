// SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
// Copyright 2026 Mahan Imanian. See LICENSE.

use std::path::PathBuf;

/// Matches the app's bundle identifier, so the uninstaller's "delete app data" option covers it.
pub const DATA_DIR_NAME: &str = "app.tunray.desktop";
/// Earlier names of the data folder, newest first: the bundle id before the rename, then the first one.
#[cfg(windows)]
const OLD_DIR: &str = "app.vpn-app.desktop";
#[cfg(windows)]
const OLDEST_DIR: &str = "vpn-app";
#[cfg(windows)]
const FILES: &[&str] = &["profiles.json", "results.json", "sysproxy.journal.json"];

#[cfg(windows)]
fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

/// Moves data from the old folder, which a per-user install would now use as its program folder.
#[cfg(windows)]
pub fn data_dir() -> PathBuf {
    let dir = local_app_data().join(DATA_DIR_NAME);
    // The web view may create the new folder first, so the engine's own files move one by one.
    let previous = local_app_data().join(OLD_DIR);
    if previous.join("profiles.json").exists() && !dir.join("profiles.json").exists() && std::fs::create_dir_all(&dir).is_ok() {
        for e in std::fs::read_dir(&previous).into_iter().flatten().flatten() {
            let name = e.file_name();
            let is_engine_file = name.to_string_lossy().ends_with(".json") || name == "logs";
            if is_engine_file {
                let to = dir.join(&name);
                if to.is_dir() {
                    let _ = std::fs::remove_dir_all(&to);
                } else {
                    let _ = std::fs::remove_file(&to);
                }
                let _ = std::fs::rename(e.path(), to);
            }
        }
    }
    let old = local_app_data().join(OLDEST_DIR);
    for f in FILES {
        let (from, to) = (old.join(f), dir.join(f));
        if from.exists() && !to.exists() {
            let _ = std::fs::create_dir_all(&dir);
            if std::fs::rename(&from, &to).is_err() && std::fs::copy(&from, &to).is_ok() {
                let _ = std::fs::remove_file(&from);
            }
        }
    }
    dir
}

#[cfg(target_os = "linux")]
pub fn data_dir() -> PathBuf {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    let dir = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from).filter(|p| p.is_absolute()).map(|p| p.join(".local/share")))
        .expect("Set HOME or XDG_DATA_HOME")
        .join("tunray");
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).expect("Cannot create TunRay data directory");
    let m = dir.symlink_metadata().expect("Cannot check TunRay storage");
    assert!(m.is_dir() && m.uid() == std::fs::metadata("/proc/self").unwrap().uid() && m.mode() & 0o077 == 0, "TunRay storage must be private");
    dir
}

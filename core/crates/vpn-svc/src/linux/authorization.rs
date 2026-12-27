// SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
// Copyright 2026 Mahan Imanian. See LICENSE.
//! A one-shot root peer confirms polkit approval for this engine connection.
//! No token or password is sent to the desktop or written to disk.
use super::*;
use tokio::io::AsyncReadExt;

pub(super) struct Gate {
    pub listener: UnixListener,
    path: std::path::PathBuf,
}

impl Gate {
    pub fn bind(client: &UnixStream) -> Result<Self> {
        let pid = client.peer_cred()?.pid().context("Missing engine PID")?;
        let path = Path::new(&std::env::var_os("RUNTIME_DIRECTORY").context("Missing runtime directory")?).join(format!("authorize-{pid}"));
        if path.try_exists()? {
            fs::remove_file(&path)?;
        }
        Ok(Self { listener: UnixListener::bind(&path)?, path })
    }
}

impl Drop for Gate {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// pkexec sets PKEXEC_UID and replaces itself in the engine's child process.
pub(super) async fn confirm() -> Result<()> {
    let uid = std::env::var("PKEXEC_UID")?.parse::<u32>()?;
    let status = fs::read_to_string("/proc/self/status")?;
    let pid = status.lines().find_map(|s| s.strip_prefix("PPid:")).context("Missing parent")?.trim().parse::<u32>()?;
    ensure!(uid != 0 && pid > 1, "Invalid desktop session");
    let mut socket = UnixStream::connect(format!("/run/tunray-vpn-{uid}/authorize-{pid}")).await?;
    ensure!(timeout(Duration::from_secs(3), socket.read_u8()).await?? == 1, "Session closed");
    Ok(())
}

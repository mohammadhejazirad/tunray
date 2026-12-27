// SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
// Copyright 2026 Mahan Imanian. See LICENSE.
//! OpenConnect handles Cisco AnyConnect over TLS. Use a fixed local hook
//! instead of vpnc-script, which would also replace the machine's default routes.
use super::*;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::process::Stdio;
use tokio::io::AsyncBufReadExt;

const HOOK: &str = "/usr/lib/TunRay/tunray-svc cisco-ifup";

fn tun_address(raw: &str) -> Result<std::net::Ipv4Addr> {
    let addr: std::net::Ipv4Addr = raw.parse().context("Invalid Cisco tunnel address")?;
    ensure!(!addr.is_loopback() && !addr.is_unspecified() && !addr.is_multicast() && !addr.is_broadcast(), "Invalid Cisco tunnel address");
    Ok(addr)
}

/// Invoked by OpenConnect with vpnc-compatible environment variables. No
/// gateway-provided commands, routes, nameservers or interface names are used.
pub(super) fn configure() -> Result<()> {
    let reason = std::env::var("reason")?;
    if !matches!(reason.as_str(), "connect" | "reconnect") {
        return Ok(());
    }
    ensure!(std::env::var("TUNDEV").as_deref() == Ok(DEV), "Unexpected Cisco interface");
    let addr = tun_address(&std::env::var("INTERNAL_IP4_ADDRESS")?)?;
    let mtu = std::env::var("INTERNAL_IP4_MTU").ok().and_then(|v| v.parse::<u16>().ok()).unwrap_or(1350).clamp(1280, 1500);
    command(netenv::iproute2_path(), &["addr", "replace", &format!("{addr}/32"), "dev", DEV])?;
    if let Ok(value) = std::env::var("INTERNAL_IP6_ADDRESS") {
        let v6 = value.parse::<std::net::Ipv6Addr>()?;
        ensure!(!v6.is_loopback() && !v6.is_multicast() && !v6.is_unspecified(), "Invalid Cisco IPv6 address");
        command(netenv::iproute2_path(), &["-6", "addr", "replace", &format!("{v6}/128"), "dev", DEV, "nodad"])?;
    }
    command(netenv::iproute2_path(), &["link", "set", "dev", DEV, "mtu", &mtu.to_string(), "up"])?;
    Ok(())
}

fn gateway(host: &str, port: u16) -> Result<String> {
    ensure!(vpn_core::parse::valid_cisco_host(host) && port > 0, "Invalid Cisco gateway");
    Ok(if host.contains(':') { format!("https://[{host}]:{port}") } else { format!("https://{host}:{port}") })
}

async fn connect(profile: &vpn_core::Profile) -> Result<Child> {
    let Protocol::Cisco { auth: Some(auth) } = &profile.protocol else { bail!("Cisco AnyConnect requires a username and password") };
    ensure!(!auth.username.chars().any(char::is_control) && !auth.password.chars().any(char::is_control), "Invalid Cisco credentials");
    let bin = ["/usr/sbin/openconnect", "/usr/bin/openconnect"].into_iter().find(|p| Path::new(p).is_file()).context("Install openconnect for Cisco AnyConnect")?;
    let meta = fs::metadata(bin)?;
    ensure!(meta.uid() == 0 && meta.mode() & 0o022 == 0, "Unsafe OpenConnect permissions");

    // Password on stdin. A separate pipe carries the single validated user option
    // so neither field appears in argv, the environment or a temporary file.
    let (reader, mut writer) = std::io::pipe()?;
    writeln!(writer, "user={}", auth.username)?;
    drop(writer);
    let fd = reader.as_raw_fd();
    let mut cmd = tokio::process::Command::new(bin);
    cmd.env_clear()
        .env("PATH", "/usr/sbin:/usr/bin")
        .env("LC_ALL", "C")
        .arg(format!("--config=/proc/self/fd/{fd}"))
        // Use CSTP over TLS from the start on networks that silently drop DTLS.
        .args(["--protocol=anyconnect", "--no-dtls", "--base-mtu=1400", "--passwd-on-stdin", "--non-inter", "--no-proxy", "--reconnect-timeout=0", "--interface", DEV, "--script", HOOK])
        .arg(gateway(&profile.address, profile.port)?)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    // SAFETY: reader remains open through spawn; fcntl is async-signal-safe.
    unsafe {
        cmd.pre_exec(move || {
            if libc::fcntl(fd, libc::F_SETFD, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = cmd.spawn().context("Cannot start OpenConnect")?;
    drop(reader);
    let mut input = child.stdin.take().context("Missing OpenConnect input")?;
    input.write_all(auth.password.as_bytes()).await?;
    input.write_all(b"\n").await?;
    drop(input);
    let mut logs = BufReader::new(child.stderr.take().context("Missing OpenConnect status")?).lines();
    let mut failure = "Cisco AnyConnect could not establish the tunnel";
    loop {
        tokio::select! {
            line = logs.next_line() => {
                let Some(line) = line? else { bail!("{failure}") };
                let msg = line.to_ascii_lowercase();
                if msg.contains("server certificate verify failed") || msg.contains("certificate verification failed") {
                    bail!("Cisco gateway certificate verification failed");
                }
                if msg.contains("login failed") || msg.contains("authentication failed") || msg.contains("failed to obtain webvpn cookie") {
                    failure = "Cisco sign-in failed. Check your credentials or whether this gateway requires interactive authentication";
                }
            }
            _ = sleep(Duration::from_millis(100)) => {
                ensure!(child.try_wait()?.is_none(), "{failure}");
                if owns_tun(&child) && netenv::adapters()?.iter().any(|a| a.name == DEV && a.up && !a.ipv4.is_empty()) {
                    break;
                }
            }
        }
    }
    tokio::spawn(async move { while let Ok(Some(_)) = logs.next_line().await {} });
    Ok(child)
}

pub(super) async fn start(plan: proto::StartPlan, uid: u32, desktop: u32, generation: u64) -> Result<Session> {
    let dns = plan.dns.unwrap_or("1.1.1.1".parse()?);
    ensure!(!dns.is_loopback(), "Choose a non-loopback VPN DNS address");
    let began = std::time::Instant::now();
    let child = timeout(Duration::from_secs(30), connect(&plan.profile)).await.context("Cisco AnyConnect connection timed out")??;
    let mut session = Session { child, uid, logout: true, metrics: None, generation, status: Status::default() };
    install_policy(uid, desktop, dns)?;
    ensure!(session.child.try_wait()?.is_none(), "Cisco AnyConnect stopped during setup");
    session.status =
        Status { running: true, phase: Phase::Running, profile: Some(plan.profile.id), verified_ms: Some(began.elapsed().as_millis() as u32), adapter: Some(DEV.into()), ..Default::default() };
    Ok(session)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_typed_addresses_and_ports() {
        assert_eq!(gateway("vpn.example.org", 8443).unwrap(), "https://vpn.example.org:8443");
        assert_eq!(gateway("2001:db8::1", 443).unwrap(), "https://[2001:db8::1]:443");
        assert!(gateway("example.org", 0).is_err());
        assert!(gateway("user@vpn.example.org", 443).is_err());
        for v in ["127.0.0.1", "0.0.0.0", "10.0.0.1 dev eth0", "10.0.0.1/8", "224.0.0.1"] {
            assert!(tun_address(v).is_err());
        }
    }
}

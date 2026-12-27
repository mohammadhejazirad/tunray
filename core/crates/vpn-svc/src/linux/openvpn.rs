// SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
// Copyright 2026 Mahan Imanian. See LICENSE.
//! Linux uses the distribution's OpenVPN. Only the service can install policy routes.
use super::*;
use std::process::Stdio;
use tokio::io::AsyncBufReadExt;
use vpn_core::model::OvpnAuth;

fn client_config(config: &str, auth: Option<&OvpnAuth>, required: bool) -> Result<String> {
    vpn_core::parse::ovpn::verify_clean(config)?;
    let mut out = String::new();
    for line in config.lines() {
        let directive = line.split_whitespace().next().unwrap_or("");
        if matches!(directive, "block-outside-dns" | "route-method" | "route-delay" | "route" | "route-ipv6" | "redirect-gateway" | "redirect-private" | "auth-retry" | "mute" | "tun-ipv6") {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    if let Some(a) = auth {
        for field in [&a.username, &a.password] {
            ensure!(!field.is_empty() && !field.chars().any(char::is_control) && !field.trim_start().starts_with('<'), "Invalid OpenVPN sign-in details");
        }
        out.push_str(&format!("<auth-user-pass>\n{}\n{}\n</auth-user-pass>\n", a.username, a.password));
    } else {
        ensure!(!required, "This OpenVPN server needs a username and password");
    }
    Ok(out)
}

pub(super) async fn start(plan: proto::StartPlan, uid: u32, desktop: u32, generation: u64) -> Result<Session> {
    let Protocol::OpenVpn { config, auth, needs_auth } = &plan.profile.protocol else { unreachable!() };
    let config = client_config(config, auth.as_ref(), *needs_auth)?;
    let dns = plan.dns.unwrap_or("1.1.1.1".parse()?);
    ensure!(!dns.is_loopback(), "Choose a non-loopback VPN DNS address");
    let bin = ["/usr/sbin/openvpn", "/usr/bin/openvpn"].into_iter().find(|p| Path::new(p).is_file()).context("OpenVPN isn't installed. Install the distribution's openvpn package.")?;
    let meta = fs::metadata(bin)?;
    ensure!(meta.uid() == 0 && meta.mode() & 0o022 == 0, "Unsafe OpenVPN permissions");
    let began = std::time::Instant::now();
    let mut child = tokio::process::Command::new(bin)
        .env_clear()
        .env("PATH", "/usr/sbin:/usr/bin")
        .env("LC_ALL", "C")
        .args([
            "--config",
            "stdin",
            "--dev",
            DEV,
            "--dev-type",
            "tun",
            "--disable-dco",
            "--script-security",
            "0",
            "--route-noexec",
            "--route-nopull",
            "--auth-retry",
            "none",
            "--remap-usr1",
            "SIGTERM",
            "--verb",
            "3",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .context("OpenVPN couldn't be started")?;
    let mut input = child.stdin.take().context("Missing OpenVPN input")?;
    let mut logs = BufReader::new(child.stdout.take().context("Missing OpenVPN status")?).lines();
    // Never relay raw logs, server names, the inline certificate or the credentials.
    let ready = async {
        input.write_all(config.as_bytes()).await?;
        drop(input);
        drop(config);
        let mut rejected = false;
        while let Some(line) = logs.next_line().await? {
            if line.contains("AUTH_FAILED") {
                bail!("OpenVPN authentication failed. Check the VPN username and password.")
            }
            if line.contains("VERIFY ERROR") {
                bail!("OpenVPN server certificate verification failed")
            }
            if line.contains("Options error:") {
                // route-nopull discards server-pushed routes and DNS with this same
                // diagnostic. Only a subsequent exit makes it a start failure.
                rejected = true;
            }
            if line.contains("Cannot load") {
                bail!("OpenVPN could not load its certificate or key")
            }
            if line.contains("Initialization Sequence Completed") && owns_tun(&child) {
                return Ok(());
            }
        }
        ensure!(!rejected, "OpenVPN rejected an option in the imported configuration");
        bail!("OpenVPN exited before connecting. Check the certificate, TLS settings and server availability.")
    };
    timeout(Duration::from_secs(30), ready).await.context("OpenVPN didn't finish connecting in 30 seconds")??;
    tokio::spawn(async move { while let Ok(Some(_)) = logs.next_line().await {} });
    let mut session = Session { child, uid, logout: false, metrics: None, generation, status: Status::default() };
    let adapters = netenv::adapters()?;
    ensure!(adapters.iter().any(|a| a.name == DEV && a.up && !a.ipv4.is_empty()), "OpenVPN did not provide a tunnel IPv4 address");
    install_policy(uid, desktop, dns)?;
    ensure!(session.child.try_wait()?.is_none(), "OpenVPN stopped during setup");
    session.status =
        Status { running: true, phase: Phase::Running, profile: Some(plan.profile.id), verified_ms: Some(began.elapsed().as_millis() as u32), adapter: Some(DEV.into()), ..Default::default() };
    Ok(session)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inline_credentials_cannot_add_options() {
        let parsed = vpn_core::parse::ovpn::parse_ovpn("client\nremote vpn.example.org 1194\nblock-outside-dns\nredirect-gateway def1\n", None).unwrap();
        let Protocol::OpenVpn { config, .. } = parsed.profile.protocol else { panic!() };
        let mut a = OvpnAuth { username: "test".into(), password: "example".into() };
        let text = client_config(&config, Some(&a), true).unwrap();
        assert!(!text.contains("redirect-gateway") && !text.contains("block-outside-dns"));
        assert!(text.contains("<auth-user-pass>\ntest\nexample\n</auth-user-pass>"));
        assert!(client_config(&config, None, true).is_err());
        for v in ["\nup bad", "</auth-user-pass>", "  </auth-user-pass>"] {
            a.password = v.into();
            assert!(client_config(&config, Some(&a), true).is_err());
        }
        assert!(client_config(&format!("{config}plugin bad.so\n"), None, false).is_err());
    }
}

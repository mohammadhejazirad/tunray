// SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
// Copyright 2026 Mahan Imanian. See LICENSE.
//! A systemd socket grants a single desktop UID permission to operate a tunnel.
//! The service and Xray run as a dedicated system account with CAP_NET_ADMIN.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    net::IpAddr,
    os::{fd::FromRawFd, unix::fs::MetadataExt},
    path::Path,
    process::Command,
    time::Duration,
};
use tokio::{
    io::{AsyncWriteExt, BufReader},
    net::{UnixListener, UnixStream},
    process::Child,
    time::{sleep, timeout},
};
use vpn_core::{
    model::Protocol,
    netenv,
    xray::{
        config::{self, Credentials, LocalInbound, TunOptions},
        core::CoreStore,
        process, stats,
    },
};
use vpn_svc::proto::{self, ClientMessage, Event, Phase, Request, ServerMessage, Status};

mod authorization;
mod cisco;
mod openvpn;

const DEV: &str = "TunRay";
const TABLE: &str = "20266";
const PRIORITY: &str = "9988";
const FAMILIES: [&str; 2] = ["-4", "-6"];

fn command(tool: &str, args: &[&str]) -> Result<String> {
    let out = Command::new("/usr/bin/timeout").arg("5").arg(tool).args(args).output()?;
    ensure!(out.status.success(), "{tool} {} failed: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim());
    Ok(String::from_utf8(out.stdout)?)
}

fn rule(family: &str, action: &str, uid: u32) -> Result<()> {
    // Exempt only the private service account, never the desktop user's traffic.
    command(netenv::iproute2_path(), &[family, "rule", action, "not", "uidrange", &format!("{uid}-{uid}"), "pref", PRIORITY, "lookup", TABLE, "protocol", "241"])?;
    Ok(())
}

fn preflight() -> Result<()> {
    ensure!(Path::new("/dev/net/tun").exists(), "Linux TUN is unavailable");
    ensure!(!Path::new("/sys/class/net/TunRay").exists(), "A TunRay interface already exists");
    for family in FAMILIES {
        let rules = command(netenv::iproute2_path(), &[family, "rule", "show"])?;
        ensure!(!rules.lines().any(|l| l.starts_with("9988:") || l.contains("lookup 20266")), "Conflicting VPN policy rule");
        let routes = command(netenv::iproute2_path(), &[family, "route", "show", "table", "all"])?;
        ensure!(!routes.lines().any(|l| l.contains("table 20266")), "VPN routing table is already in use");
    }
    Ok(())
}

fn marker(family: &str) -> std::path::PathBuf {
    Path::new(&std::env::var_os("RUNTIME_DIRECTORY").expect("systemd runtime directory")).join(format!("rule{family}"))
}

fn cleanup(uid: u32) -> Result<()> {
    for f in FAMILIES {
        let path = marker(f);
        if path.exists() {
            if let Err(e) = rule(f, "del", uid)
                && command(netenv::iproute2_path(), &[f, "rule", "show"])?.lines().any(|l| l.starts_with("9988:") && l.contains("lookup 20266"))
            {
                return Err(e);
            }
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

struct Session {
    child: Child,
    logout: bool,
    uid: u32,
    status: Status,
    metrics: Option<u16>,
    generation: u64,
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Err(e) = cleanup(self.uid) {
            eprintln!("TunRay cleanup: {e}");
        }
        let _ = self.child.start_kill();
    }
}

fn owns_tun(child: &Child) -> bool {
    let Some(pid) = child.id() else { return false };
    fs::read_dir(format!("/proc/{pid}/fdinfo"))
        .into_iter()
        .flatten()
        .flatten()
        .any(|fd| fs::read_to_string(fd.path()).is_ok_and(|s| s.lines().any(|l| l.strip_prefix("iff:").is_some_and(|v| v.trim() == DEV))))
}

fn install_routes(uid: u32, desktop: u32, subnet: std::net::Ipv4Addr, dns: IpAddr, mtu: u16) -> Result<()> {
    let addr = std::net::Ipv4Addr::from(u32::from(subnet) + 1);
    command(netenv::iproute2_path(), &["addr", "add", &format!("{addr}/30"), "dev", DEV])?;
    command(netenv::iproute2_path(), &["link", "set", "dev", DEV, "mtu", &mtu.to_string(), "up"])?;
    if ipv6_enabled() {
        command(netenv::iproute2_path(), &["-6", "addr", "add", config::TUN_IPV6, "dev", DEV, "nodad"])?;
    }
    install_policy(uid, desktop, dns)
}

fn ipv6_enabled() -> bool {
    fs::read_to_string("/proc/sys/net/ipv6/conf/TunRay/disable_ipv6").is_ok_and(|v| v.trim() == "0")
}

fn install_policy(uid: u32, desktop: u32, dns: IpAddr) -> Result<()> {
    let v6 = ipv6_enabled();
    if !v6 {
        ensure!(!netenv::adapters()?.iter().any(|a| a.up && !a.ipv6.is_empty() && a.name != "lo"), "IPv6 unavailable on the tunnel but enabled elsewhere");
    }
    for f in FAMILIES {
        if f == "-6" && !v6 {
            continue;
        }
        // Device routes disappear with the non-persistent TUN descriptor.
        command(netenv::iproute2_path(), &[f, "route", "add", "default", "dev", DEV, "table", TABLE])?;
        fs::write(marker(f), b"241")?;
        rule(f, "add", uid)?;
        let dest = if f == "-4" { "192.0.2.1" } else { "2001:db8::1" };
        let route = command(netenv::iproute2_path(), &[f, "route", "get", dest, "uid", &desktop.to_string()])?;
        ensure!(route.contains("dev TunRay "), "Another route takes precedence over TunRay");
    }
    let resolvers = fs::read_to_string("/etc/resolv.conf")?;
    if resolvers.lines().any(|l| l.trim().starts_with("nameserver 127.0.0.53")) {
        // Per-link settings are discarded by resolved when the core closes its TUN.
        command("/usr/bin/resolvectl", &["dns", DEV, &dns.to_string()])?;
        command("/usr/bin/resolvectl", &["domain", DEV, "~."])?;
    }
    Ok(())
}

async fn start(plan: proto::StartPlan, uid: u32, desktop: u32, generation: u64) -> Result<Session> {
    preflight()?;
    if matches!(plan.profile.protocol, Protocol::Cisco { .. }) {
        return cisco::start(plan, uid, desktop, generation).await;
    }
    if matches!(plan.profile.protocol, Protocol::OpenVpn { .. }) {
        return openvpn::start(plan, uid, desktop, generation).await;
    }
    let store = CoreStore::new("/usr/lib/TunRay/cores");
    let (version, _) = vpn_core::xray::core::PINNED[0];
    let bin = store.verify(version)?;
    let meta = fs::metadata(&bin)?;
    ensure!(meta.uid() == 0 && meta.mode() & 0o022 == 0, "Unsafe installed Xray permissions");
    let dial = vpn_core::chain::dialled(&plan.profile);
    let server_ips = timeout(Duration::from_secs(8), tokio::net::lookup_host((dial.address.as_str(), dial.port))).await??.map(|s| s.ip()).collect::<Vec<_>>();
    ensure!(!server_ips.is_empty(), "Cannot resolve the selected VPN server");
    let used = netenv::adapters()?.into_iter().flat_map(|a| a.ipv4).collect::<Vec<_>>();
    let subnet = netenv::pick_tun_subnet(&used).context("No free tunnel subnet")?;
    let ports = process::free_ports(3)?;
    let local = LocalInbound::loopback(ports[0], ports[1], Credentials::random());
    let mtu = plan.mtu.unwrap_or(1400);
    let dns = plan.dns.unwrap_or("1.1.1.1".parse()?);
    ensure!(!dns.is_loopback(), "Choose a non-loopback VPN DNS address");
    let opts = TunOptions { subnet, mtu, server_ips, fragment: plan.fragment, metrics_port: Some(ports[2]), ..Default::default() };
    let mut cfg = config::tun_config(&plan.profile, &local, &opts)?;
    let tun = cfg["inbounds"].as_array_mut().unwrap().iter_mut().find(|i| i["tag"] == "in-tun").context("Missing TUN inbound")?;
    // Linux owns addressing and policy routing. Do not pass Wintun options to Xray.
    tun["settings"] = json!({"name":DEV,"mtu":mtu});
    let rules = cfg["routing"]["rules"].as_array_mut().unwrap();
    rules.iter_mut().filter(|r| r["inboundTag"] == json!(["in-tun"]) && r["port"] == "53").for_each(|r| r["network"] = json!("tcp,udp"));
    let custom = plan.routing.xray_rules();
    ensure!(!custom.iter().any(|r| r.get("process").is_some()), "Linux VPN does not support process-name rules");
    rules.extend(custom);
    cfg["dns"]["servers"] = json!([{"address":format!("tcp://{dns}"),"timeoutMs":5000}]);
    cfg["log"] = json!({"loglevel":"none"});
    let child = process::spawn(&bin, &cfg).await?;
    let mut s = Session { child, uid, logout: false, metrics: Some(ports[2]), generation, status: Status::default() };
    process::wait_port_or_exit(&mut s.child, ports[0], Duration::from_secs(8)).await?;
    for _ in 0..100 {
        if owns_tun(&s.child) {
            break;
        }
        sleep(Duration::from_millis(20)).await;
    }
    ensure!(owns_tun(&s.child), "Xray could not acquire the Linux TUN device");
    let proxy = format!("socks5h://{}:{}@127.0.0.1:{}", local.creds.user, local.creds.pass, ports[0]);
    let ms = vpn_core::connect::verify_through(&proxy, &plan.probe, Duration::from_secs(10)).await.map_err(|_| anyhow::anyhow!("The VPN server did not pass the connection test"))?;
    install_routes(uid, desktop, subnet.0, dns, mtu)?;
    ensure!(s.child.try_wait()?.is_none(), "Xray exited during tunnel setup");
    s.status = Status { running: true, phase: Phase::Running, profile: Some(plan.profile.id), verified_ms: Some(ms), adapter: Some(DEV.into()), ..Default::default() };
    Ok(s)
}

async fn stop(session: &mut Option<Session>) -> Result<()> {
    if let Some(mut s) = session.take() {
        // Give OpenConnect time to invalidate its cookie at the gateway.
        // Leave the policy in place until the tunnel closes or we force a stop.
        if s.logout
            && let Some(pid) = s.child.id()
        {
            // SAFETY: this is our own unreaped child. Its PID cannot be reused.
            unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
            if let Ok(result) = timeout(Duration::from_secs(2), s.child.wait()).await {
                result?;
                return cleanup(s.uid);
            }
        }
        let cleaned = cleanup(s.uid);
        s.child.kill().await?;
        cleaned?;
    }
    Ok(())
}

async fn handle(req: Request, session: &mut Option<Session>, uid: u32, desktop: u32, generation: u64) -> Result<Value> {
    Ok(match req {
        Request::Hello => json!(proto::Hello { version: proto::FINALMASK_VERSION, build: env!("CARGO_PKG_VERSION").into(), elevated: true }),
        Request::Status => json!(session.as_ref().map(|s| s.status.clone()).unwrap_or_default()),
        Request::Stop => {
            stop(session).await?;
            json!(Status::default())
        }
        Request::Start { profile, routing, dns, mtu, probe, interface, kill_switch, fragment, .. } => {
            ensure!(kill_switch.is_none(), "Linux kill switch unavailable");
            ensure!(interface.is_none(), "Chaining through another VPN is unavailable");
            let mut plan = proto::validate_start(&profile, &routing, dns.as_deref(), mtu, probe.as_deref(), None).map_err(anyhow::Error::msg)?;
            plan.fragment = proto::validate_fragment(fragment).map_err(anyhow::Error::msg)?;
            stop(session).await?;
            let active = start(plan, uid, desktop, generation).await?;
            let reply = json!(active.status);
            *session = Some(active);
            reply
        }
        Request::Traffic => {
            if let Some(s) = session
                && let Some(port) = s.metrics
                && let Ok(c) = stats::read(port).await
            {
                json!(proto::Traffic { session: s.generation, up: c.up, down: c.down, server_down: c.server_down })
            } else {
                Value::Null
            }
        }
        _ => bail!("This operation requires a VPN reconnect or is unsupported on Linux"),
    })
}

async fn serve(stream: UnixStream, uid: u32, desktop: u32) -> Result<()> {
    let gate = authorization::Gate::bind(&stream)?;
    let mut approved = false;
    let (read, mut write) = stream.into_split();
    let mut reader = BufReader::new(read);
    let mut session: Option<Session> = None;
    let mut interval = tokio::time::interval(Duration::from_millis(500));
    let mut buf = Vec::new();
    loop {
        let msg = tokio::select! {
            root = gate.listener.accept(), if !approved => {
                let (mut peer, _) = root?;
                if peer.peer_cred()?.uid() == 0 && peer.write_u8(1).await.is_ok() {
                    approved = true;
                }
                continue;
            }
            line=proto::read_line_capped(&mut reader,&mut buf,proto::MAX_LINE)=>{
                if !line?{break}
                let ClientMessage{id,req}=serde_json::from_slice(&buf)?;
                buf.clear();
                let result=if !approved && matches!(req, Request::Start{..}) {
                    Err(anyhow::anyhow!("Authorize this TunRay session before connecting"))
                } else {
                    handle(req,&mut session,uid,desktop,id).await
                };
                ServerMessage::Reply{id,ok:result.is_ok(),data:result.unwrap_or_else(|e|json!({"message":format!("{e:#}")}))}
            }
            _=interval.tick()=>{
                let Some(s)=session.as_mut() else {continue};
                if s.child.try_wait()?.is_none(){continue}
                session.take();
                ServerMessage::Push{event:Event::Status{status:Status{error:Some("Linux VPN core stopped".into()),..Default::default()}}}
            }
        };
        let mut bytes = serde_json::to_vec(&msg)?;
        bytes.push(b'\n');
        timeout(Duration::from_secs(5), write.write_all(&bytes)).await??;
    }
    stop(&mut session).await
}

pub async fn run() -> Result<()> {
    let uid = fs::metadata("/proc/self")?.uid();
    if uid == 0 && std::env::args().nth(1).as_deref() == Some("authorize") {
        return authorization::confirm().await;
    }
    ensure!(uid != 0, "The VPN service requires a dedicated non-root account");
    let arg = std::env::args().nth(1).context("Start the VPN socket through systemd")?;
    if arg == "cisco-ifup" {
        return cisco::configure();
    }
    if arg == "cleanup" {
        return cleanup(uid);
    }
    let desktop = arg.parse::<u32>()?;
    ensure!(uid != desktop && desktop != 0, "Separate desktop and service accounts required");
    ensure!(std::env::var("LISTEN_FDS").as_deref() == Ok("1") && std::env::var("LISTEN_PID")? == std::process::id().to_string(), "Expected a systemd socket");
    // SAFETY: the single systemd listener starts at fd 3. Take ownership once.
    let socket = unsafe { std::os::unix::net::UnixListener::from_raw_fd(3) };
    socket.set_nonblocking(true)?;
    let listener = UnixListener::from_std(socket)?;
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    loop {
        let (stream, _) = tokio::select! {r=listener.accept()=>r?,_=term.recv()=>break};
        if stream.peer_cred()?.uid() != desktop {
            continue;
        }
        tokio::select! {
            result=serve(stream,uid,desktop)=>if result.is_err(){eprintln!("VPN client disconnected")},
            _=term.recv()=>break,
        }
    }
    Ok(())
}

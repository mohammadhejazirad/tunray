# Ubuntu VPN verification

Tested locally on Ubuntu 26.04.1 x86_64 with GNOME, systemd and the resolved stub. The installed Debian package was upgraded in place. The daemon reported seven profiles and one subscription after migration. Both stores had encrypted headers.

- Rust formatting and Clippy passed. Workspace rerun with three test threads passed 378 tests with 9 ignored after a localhost traffic test failed in the first run.
- A clean npm install required the CI version (11.6.2). npm 11.20.0 rejected the upstream lockfile. TypeScript, theme checks, lint with warnings, Vite and Tauri release packaging completed.
- The isolated Linux TUN fixture exercised IPv4 and IPv6, a Rules block and Global forwarding, then verified cleanup.
- On the host, a subscribed VLESS server passed two cycles each of Rules and Global through daemon IPC. IPv4 and IPv6 route lookups selected TunRay. The second cycle verified uncached resolution of the configured probe hostname through TunRay. Curl with proxies disabled received HTTP 204 with increasing TUN receive counters. The link disappeared and policy rules and resolved DNS and domain lists matched their initial values after each disconnect.
- Other profiles had inconsistent connectivity or were rejected by Xray. There was no live public IPv6 endpoint check, firewall leak test, Windows regression run or Ubuntu 24.04 run. The GUI was launched, but the live test did not automate GUI clicks.

## 0.2.13 local verification

On Ubuntu 26.04.1 x86_64 the DEB upgraded the installed 0.2.11 preview without removing profiles. The installed binaries matched the final package. Desktop accessibility reported the v0.2.13 label.

The isolated test rejects an unapproved VPN start, authorizes a client, connects through Xray in Global and Rules modes, and exercises an OpenVPN server that pushes a gateway and DNS. The live test connected twice through one stored OpenVPN profile in the same authorized desktop session. Each time the resolver used TunRay, a probe with proxies disabled returned HTTP 204, tunnel receive bytes increased, and disconnect restored the original policy rules and resolver settings. IPv6 route selection was checked without an external IPv6 probe.

The Linux updater identified 0.2.12 as newer than 0.2.11 and older than the local 0.2.13 build. Offline tests checked package sizes, SHA-256 and version handling. A newer published package was unavailable to exercise the full update button flow.

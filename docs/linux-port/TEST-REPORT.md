# Ubuntu VPN verification

Tested locally on Ubuntu 26.04.1 x86_64 with GNOME, systemd and the resolved stub. The installed Debian package was upgraded in place. The daemon reported seven profiles and one subscription after migration. Both stores had encrypted headers.

- Rust formatting and Clippy passed. Workspace rerun with three test threads passed 378 tests with 9 ignored after a localhost traffic test failed in the first run.
- A clean npm install required the CI version (11.6.2). npm 11.20.0 rejected the upstream lockfile. TypeScript, theme checks, lint with warnings, Vite and Tauri release packaging completed.
- The isolated Linux TUN fixture exercised IPv4 and IPv6, a Rules block and Global forwarding, then verified cleanup.
- On the host, a subscribed VLESS server passed two cycles each of Rules and Global through daemon IPC. IPv4 and IPv6 route lookups selected TunRay. The second cycle verified uncached resolution of the configured probe hostname through TunRay. Curl with proxies disabled received HTTP 204 with increasing TUN receive counters. The link disappeared and policy rules and resolved DNS and domain lists matched their initial values after each disconnect.
- Other profiles had inconsistent connectivity or were rejected by Xray. There was no live public IPv6 endpoint check, firewall leak test, Windows regression run or Ubuntu 24.04 run. The GUI was launched, but the live test did not automate GUI clicks.

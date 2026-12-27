# Native Linux preview

React calls the same Tauri commands as Windows. WebKitGTK renders the page. The shell opens the per-user engine socket and starts a sibling tunrayd on demand. The desktop and daemon run as the signed-in user. The daemon owns profiles, subscription refresh, tests and connections. The shared protocol still uses newline-delimited JSON, version 1. The connection snapshot includes linux_gnome on Linux to distinguish GNOME from other desktops.

The daemon binds under XDG_RUNTIME_DIR/tunray, takes an exclusive directory lock, verifies the socket type before stale removal and checks SO_PEERCRED on both ends. Frames have a 32 MiB limit, a 30 second completion timeout and 32 concurrent handlers per client. The shell retries startup and reconnects. SIGTERM, Ctrl+C and shutdown trigger normal cleanup.

The daemon uses XDG_DATA_HOME/tunray (default ~/.local/share/tunray) for encrypted profile and subscription stores, other JSON files, logs and the system proxy journal. The shell keeps window state under XDG_STATE_HOME/app.tunray.desktop. Login startup uses XDG_CONFIG_HOME/autostart/tunray.desktop. No database migration or Windows DPAPI conversion is performed.

App Ports runs verified Xray with configuration on stdin. The daemon checks the loopback listening socket inode against the child's open descriptors. Parent thread death terminates the child. Linux skips the Windows prewarmed process pool. iproute2 supplies interface and address snapshots to existing network-change logic.

System Proxy uses a mixed loopback port and Gio through isolated system Python. GNOME uses GSettings and Plasma uses KConfig with a KIO reload signal. The helper locks the data directory, journals affected values before changes and leaves the ignore list alone. Disconnect and engine startup attempt recovery. Apps that ignore desktop proxies remain direct.

VPN Mode uses a per-UID systemd socket. A dedicated service starts verified Xray and routes IPv4 and available IPv6 through TunRay using table 20266 and rule priority 9988. Traffic from the service UID bypasses these rules to avoid loops. LAN and DNS handling precede custom rules. With the local resolved stub the service assigns per-link DNS and the ~. domain. Closing the TUN removes its routes and DNS configuration. The service removes its policy rules on disconnect and on unit cleanup.

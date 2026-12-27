# Feature parity for 0.2.13

Windows entries describe the existing implementation. Windows tests have not run in this workspace.

| Feature | Windows | Linux x86_64 preview |
|---|---|---|
| Desktop | WebView2 | WebKitGTK, X11 and Wayland startup tested |
| Engine | Named pipe with SID check | Private Unix socket and peer UID checks |
| App Ports | Xray | Verified Xray 26.11.9, authenticated HTTP and SOCKS5 tested |
| System Proxy | Windows proxy and RunOnce | Experimental GNOME and KDE Plasma proxy, previous values restored on disconnect or next launch, no login-only recovery |
| App selection | Process enumeration | Unavailable |
| Server protocols | Shared parser and Xray | Shared configs, local VLESS exercised, no claim of live coverage for all protocols |
| Tests, switches, subscription updates | Shared daemon | Shared code and fixture tests, external providers untested |
| Stored secrets | DPAPI for OpenVPN | Secret Service, encrypted profile and subscription stores, session-only local credentials |
| Startup | Registry | Optional XDG desktop entry, unverified login |
| Tray, shortcuts, notifications, themes, RTL | Existing shell | Shared code, desktop-specific behavior unverified |
| VPN, DNS, IPv6 routing and firewall | Windows service, Wintun and WFP | Experimental Global and Rules TUN with resolved integration, no firewall |
| Cisco AnyConnect | Unavailable | System OpenConnect, TLS with username and password, full tunnel only |
| OpenVPN | Bundled Windows binaries | System OpenVPN 2.6+ with inline certificates and optional credentials, full tunnel only |
| Distribution | NSIS and signed updater | DEB and RPM with on-demand upgrades from the fork, manual AppImage and archive downloads |

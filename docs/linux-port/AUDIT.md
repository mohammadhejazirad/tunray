# Linux audit at 4a925a3

| Area | Windows dependency | Linux requirement | Risk | Initial status and test |
|---|---|---|---|---|
| vpn-ipc, vpnd/main, shell/main | SID and named pipes | UID and private Unix socket | high | compile failure, check peer and concurrent startup |
| vpn-core/paths, vpnd/store, shell/window_state | LocalAppData | private XDG storage | high | cwd fallback, test restart |
| vpn-core/secret, sysproxy | DPAPI, registry and RunOnce | Secret Service and GSettings | high | stubs, test locked keyring and external settings |
| vpn-core/netenv, xray/process | IP Helper and Job Objects | iproute2 and child supervision | high | incomplete, check port conflicts and crashes |
| vpn-svc, vpnd/vpnsvc, vpnctl | SCM, WFP, Wintun, OpenVPN DLLs | isolated systemd service, TUN, resolved, nftables | critical | unavailable, VM tests required |
| shell/main, update, tray, hotkeys | WebView2, NSIS, registry | GTK, XDG, desktop integration | medium | compile failure, test X11 and Wayland |
| stage-engine, fetch-cores, workflows | MSVC sidecars and PE pins | ELF and separate asset pins | high | missing, inspect packages and verify hashes |

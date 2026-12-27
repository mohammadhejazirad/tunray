# Troubleshooting and recovery

- If the engine cannot start, run TunRay from a terminal as the logged-in user. Verify XDG_RUNTIME_DIR, its ownership and mode 0700. Keep tunrayd beside TunRay. The engine rejects another active listener and removes a stale socket only after acquiring its lock.
- If Xray verification fails, reinstall from trusted files. For development, run bash scripts/fetch-cores.sh and rebuild. Do not replace the pinned digest with a local checksum.
- If browsers on GNOME or Plasma stop working after a crash, reopen TunRay in the same session, disconnect and quit. If recovery reports outside changes, inspect the proxy in the desktop settings and compare with the first object in sysproxy.journal.json under the data directory. Restore only affected values. Move the journal aside after verifying your configuration with the engine stopped. For VPN Mode check systemctl status "tunray-vpn@$(id -u).socket", ip rule and resolvectl status TunRay. Disconnect before stopping the service.
- If profiles fail to load, keep keyring.ref, encrypted files and the original Secret Service key together. Unlock the same desktop account's keyring and restart. Without the key, restore a separately secured export. Windows DPAPI passwords must be entered again.
- If the AppImage cannot mount, run it with APPIMAGE_EXTRACT_AND_RUN=1. Use a private, executable directory. Never disable the WebKit sandbox or AppArmor.
- Report platform, desktop, display server, GLIBC version and reproduction steps. Review diagnostic files for private information before sharing.

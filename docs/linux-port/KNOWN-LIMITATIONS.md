# Known limitations

VPN Mode requires systemd, /dev/net/tun and the installed service. Process rules, chaining through another VPN, the kill switch and OpenVPN connections are unavailable. It cannot provide leak protection, including during switching or a crash. Never rely on it for system-wide isolation. Some secondary screens still reference Windows. The desktop proxy is experimental, GNOME only, and preserves GNOME's exceptions. KDE users should choose App Ports.

Global shortcuts may be unavailable under Wayland. The tray may require an indicator extension. Live desktop integration, login recovery, clipboard, file dialogs, scaling, accessibility and translations need manual QA. During smoke tests GTK logged a scale-factor assertion and an indicator deprecation warning. The fallback show timer fired before the React paint marker.

Local packages target x86_64 and require glibc 2.39 or newer. Do not install on stock Ubuntu 22.04 or Debian 12. Debian 13, ARM64 and Windows regression checks remain untested. Packages are unsigned and do not install updates. AppImage extraction needs temporary disk space. GNOME integration needs system Python GI bindings even in portable distributions.

The daemon keeps the data encryption key in memory after unlocking. An unavailable keyring can prevent saving edits. Exported backups and shared links contain secrets. Settings, diagnostics and test results are outside the encrypted stores. The daemon migrates legacy plaintext Linux stores on first unlock. Automatic keyring item cleanup and recovery after key loss are unsupported.

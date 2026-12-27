# Installing the Linux preview

Use a private directory on a trusted Linux filesystem. Compare checksums with a trusted copy before installing. The local packages are unsigned. On Ubuntu x86_64 from dist/linux run

```bash
sha256sum -c SHA256SUMS.txt
sudo apt install ./TunRay_0.2.12_amd64.deb
sudo systemctl enable --now "tunray-vpn@$(id -u).socket"
TunRay
```

Enable the socket only for a trusted account. It grants control over routing on the entire host. Select VPN Mode, choose Global or Rules and connect to a tested Xray server. Portable builds require the matching installed service for VPN Mode.

An experimental x86_64 RPM is also provided for recent Fedora systems with compatible libraries. Use sudo dnf install ./TunRay-0.2.12-1.x86_64.rpm and then enable the same per-user socket. Runtime compatibility with Fedora has not been verified.

Alternatively run the AppImage as your desktop user. If FUSE is unavailable use the extraction option.

```bash
chmod +x TunRay_0.2.12_amd64.AppImage
APPIMAGE_EXTRACT_AND_RUN=1 ./TunRay_0.2.12_amd64.AppImage
```

For the archive extract with tar -xzf TunRay_0.2.12_linux_x86_64.tar.gz and run ./TunRay/TunRay. Keep tunrayd and cores beside the executable. Install WebKitGTK 4.1, GTK 3, Ayatana AppIndicator, libxdo3, xdg-utils, iproute2, python3-gi, gsettings-desktop-schemas and gir1.2-secret-1. Use a graphical session with D-Bus and a private XDG runtime directory. A working Secret Service is needed for saved OpenVPN passwords.

Start with App Ports and configure each client with the current local address and credentials. Local credentials change each daemon session. GNOME users can choose Whole PC. Neither mode provides a VPN, DNS protection or a kill switch.

Before updating or uninstalling, disable Start at login, disconnect, then quit TunRay. Install a trusted newer package manually with apt. Remove with sudo apt remove tun-ray. For portable builds remove the extracted program directory or AppImage. Profiles and settings remain in the user account. To revoke access run sudo systemctl disable --now "tunray-vpn@$(id -u).socket".

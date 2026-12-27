# Installing the Linux preview

Use a private directory on a trusted Linux filesystem. Compare checksums with a trusted copy before installing. The local packages are unsigned. On Ubuntu x86_64 from dist/linux run

```bash
sha256sum -c SHA256SUMS.txt
sudo apt install ./TunRay_0.2.13_amd64.deb
sudo systemctl enable --now "tunray-vpn@$(id -u).socket"
TunRay
```

Enable the socket only for a trusted account. It grants control over routing on the entire host. Select VPN Mode, choose Global or Rules and connect to a tested Xray server. Portable builds require the matching installed service for VPN Mode.

An experimental x86_64 RPM is also provided for recent Fedora systems with compatible libraries. Use sudo dnf install ./TunRay-0.2.13-1.x86_64.rpm and then enable the same per-user socket. Runtime compatibility with Fedora has not been verified.

Alternatively run the AppImage as your desktop user. If FUSE is unavailable use the extraction option.

```bash
chmod +x TunRay_0.2.13_amd64.AppImage
APPIMAGE_EXTRACT_AND_RUN=1 ./TunRay_0.2.13_amd64.AppImage
```

For the archive extract with tar -xzf TunRay_0.2.13_linux_x86_64.tar.gz and run ./TunRay/TunRay. Keep tunrayd and cores beside the executable. Install WebKitGTK 4.1, GTK 3, Ayatana AppIndicator, libxdo3, xdg-utils, iproute2, python3-gi, gsettings-desktop-schemas and gir1.2-secret-1. Use a graphical session with D-Bus and a private XDG runtime directory. A working Secret Service is needed for saved OpenVPN passwords.

### Choosing a connection mode

- **App ports** opens HTTP and SOCKS5 ports. Configure the apps you want to use with the addresses and credentials shown in TunRay. The desktop proxy stays unchanged.
- **System Proxy** (formerly Whole PC, shown as **Proxy** in the sidebar) sets the current user's proxy on connection. GNOME uses GSettings. KDE Plasma uses KConfig and needs the matching kreadconfig and kwriteconfig tools from KDE 5 or 6. The desktop exception list stays in effect. Switching to App ports or disconnecting restores the previous settings unless another app changed them. Apps with their own networking, including many terminals and games, can go direct.
- **VPN mode** uses a virtual network adapter. Choose this for applications that ignore the system proxy. Cisco AnyConnect and OpenVPN require this mode. Neither proxy mode provides system-wide DNS protection or a kill switch.

Before updating or uninstalling, disable Start at login, disconnect, then quit TunRay. Install a trusted newer package manually with apt. Remove with sudo apt remove tun-ray. For portable builds remove the extracted program directory or AppImage. Profiles and settings remain in the user account. To revoke access run sudo systemctl disable --now "tunray-vpn@$(id -u).socket".

### VPN sessions and upgrades

The first tunnel connection in a desktop session opens the system polkit dialog. Disconnect and reconnect without entering the administrator password again. Quitting TunRay ends the session. A service restart also requires fresh approval. VPN provider usernames and passwords are separate.

Import an OpenVPN TUN profile with embedded certificates or select the companion files alongside it. Enter the provider credentials when prompted and select VPN Mode. OpenVPN uses full-tunnel routing with the VPN DNS in Settings. Rules are specific to Xray.

### Cisco AnyConnect on Linux

Install the matching DEB or RPM with its OpenConnect dependency. To replace a previous local build with the same version on Ubuntu, use `sudo apt install --reinstall ./TunRay_0.2.13_amd64.deb` from the directory containing the new package.

In **Add servers → Cisco AnyConnect**, enter one gateway per line, for example `vpn.example.org` or `vpn.example.org:8443`. Port 443 is the default. You can also paste `cisco://vpn.example.org#Office` into the regular paste box. Keep credentials out of links. Enter the provider username and password when prompted for that gateway. Use the server menu to change them later.

Choose **VPN Mode** and connect. The connection uses the configured VPN DNS and routes the whole system through the gateway. Xray rules do not apply. A successful latency check only means the TCP port answered. Check that the services you need work after connecting.

### Updater

For an installed DEB or RPM choose Settings → About → Check now. This checks the latest public release of mohammadhejazirad/tunray only on demand. Disconnect before installing, approve the package manager prompt, then quit and reopen TunRay. The updater verifies the GitHub asset size and SHA-256 digest. It does not independently authenticate the publisher. Portable builds link to the download page.

TunRay 0.2.13 is a community build from the mohammadhejazirad fork. Thanks to Mahan Imanian and the TunRay contributors.

### What's new

- **System Proxy** replaces the name Whole PC. Choose **Proxy** in the sidebar for apps that follow the desktop proxy. **App ports** is for apps you configure individually. The system proxy port stays local even when you share app ports over the LAN.
- Linux supports GNOME and KDE Plasma proxy settings. Turning off manual proxy mode outside TunRay no longer blocks recovery of the previous ports. Edits to proxy endpoints are still protected.
- The installed Linux service adds **OpenVPN TUN** and **Cisco AnyConnect** through the distribution's OpenVPN and OpenConnect packages. Both use a full tunnel. Cisco supports username and password sign-in over TLS. Browser sign-in, interactive challenges and legacy Cisco IPsec are unsupported.
- Linux VPN authorization lasts until TunRay quits or the service restarts. TunRay never stores the administrator password. The sidebar shows the app version. Installed Linux packages can check for updates in Settings → About.

### Choose a download

| Platform | Download and installation |
| --- | --- |
| Windows x64 | Use the setup EXE for VPN Mode. The portable ZIP supports App ports and System Proxy. |
| Ubuntu 24.04 / 26.04 and Debian 13 x86_64 | Download the DEB and run `sudo apt install ./TunRay_0.2.13_amd64.deb` |
| Fedora 43 / 44 x86_64 | Download the RPM and run `sudo dnf install ./TunRay-0.2.13-1.x86_64.rpm` |
| Other compatible Linux x86_64 desktops | Use the AppImage or Linux tar.gz. The portable builds require glibc 2.39+ and a working Secret Service for saved profiles. |

Disconnect and quit TunRay before replacing a previous installation. For a local Ubuntu build already numbered 0.2.13, use `sudo apt install --reinstall ./TunRay_0.2.13_amd64.deb`.

### Linux VPN Mode

Install the DEB or RPM. From a trusted desktop account, run `sudo systemctl enable --now "tunray-vpn@$(id -u).socket"` and restart TunRay. This permits system-wide routing and DNS changes after authorization. Global and Rules apply to Xray. Linux has no kill switch or process-based rules. Traffic can go direct if the tunnel stops.

### Verification and limitations

Verify downloads against **SHA256SUMS.txt**. These packages have no upstream updater signature. Install Windows builds manually. The OpenVPN source archive accompanies the Windows binaries for licence compliance. This release has no macOS, ARM or 32-bit binaries.

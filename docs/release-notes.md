Unofficial community fork of TunRay by Mahan Imanian. This release adds experimental Linux support alongside Windows x64. Install manually. These packages have no upstream updater signature. Verify downloads against SHA256SUMS.txt.

### Windows x64
- Use the setup EXE for VPN Mode. The portable ZIP supports App Ports and Whole PC.
- The OpenVPN source archive accompanies the Windows binaries for licence compliance.

### Linux x86_64
- Ubuntu 24.04 and 26.04 are the primary targets. Install the DEB with `sudo apt install ./TunRay_0.2.12_amd64.deb`.
- The RPM targets recent Fedora systems and has not been tested on a running Fedora desktop.
- AppImage and tar.gz are portable options for compatible glibc 2.39+ desktops. A working Secret Service is needed for saved profiles.
- For Global or Rules VPN Mode, install the DEB or RPM and run `sudo systemctl enable --now "tunray-vpn@$(id -u).socket"` from the trusted desktop user's terminal. This grants control over system-wide routing and DNS. Restart TunRay.
- Linux has no kill switch, OpenVPN connections or process-based rules. Traffic can go direct if the tunnel stops.

No macOS, ARM or 32-bit binaries are included. Thanks to the original TunRay project and its contributors.

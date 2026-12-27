# Build an experimental x86_64 Linux package

Use a native Linux filesystem with normal Unix permissions. Start from the repository root as a regular user. Install current stable Rust with rustfmt and clippy through a trusted package channel. Use the x86_64-unknown-linux-gnu host, Node 24 and npm 11.6.2, matching CI. With an existing Node version manager, select Node 24 and run npm install -g npm@11.6.2 in that managed environment.

```bash
bash scripts/setup-linux.sh --install
bash scripts/fetch-cores.sh
bash scripts/test-linux.sh
bash scripts/build-linux.sh
(cd dist/linux && sha256sum -c SHA256SUMS.txt)
```

Omit --install to check prerequisites without changing the system. The script lists the Ubuntu build and runtime packages. Use an absolute CARGO_TARGET_DIR outside the checkout on non-native mounts. Allow space for both Cargo workspaces. The build uses installed npm dependencies from the test step. Tauri may download Linux packaging tools on first use.

The Xray 26.11.9 Linux archive digest comes from the asset metadata at https://api.github.com/repos/XTLS/Xray-core/releases/tags/v26.11.9. Only xray is extracted. The executable hash is pinned separately in vpn-core. For offline staging supply XRAY_ARCHIVE=/absolute/path/to/Xray-linux-64.zip or retain the verified core. The tested proxy configs do not need geodata. Custom geodata rules have not been verified.

The local baseline is Ubuntu 26.04.1. The binaries reference GLIBC_2.39. Linux CI targets a 24.04 builder and tests installation in disposable 24.04 and 26.04 containers. Build from a checkout on a native Linux filesystem. The collector rejects world-writable files in DEB and RPM packages.

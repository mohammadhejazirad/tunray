#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
set -euo pipefail
packages=(build-essential git curl ca-certificates pkg-config file unzip libssl-dev libwebkit2gtk-4.1-dev
  libgtk-3-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev gir1.2-secret-1 libdbus-1-dev
  iproute2 libglib2.0-bin python3-gi dbus-daemon gnome-keyring gsettings-desktop-schemas desktop-file-utils libarchive-tools squashfs-tools xdg-utils)
missing=()
for package in "${packages[@]}"; do
  if [[ $(dpkg-query -W -f='${db:Status-Status}' "$package" 2>/dev/null || true) != installed ]]; then missing+=("$package"); fi
done
if (("${#missing[@]}")); then
  printf 'Missing packages: %s\n' "${missing[*]}"
  if [[ ${1:-} != --install ]]; then echo 'Use --install to install these packages via apt.'; exit 1; fi
  sudo apt-get update
  sudo apt-get install -y --no-install-recommends "${missing[@]}"
fi
rustc -V
cargo -V
node -v
npm -v

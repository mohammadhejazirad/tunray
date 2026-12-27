#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
set -euo pipefail
cd "$(dirname "$0")/.."
release=$(realpath "$1")
version=$2
name=TunRay_${version}_amd64
deb=$release/bundle/deb/$name.deb
image=$release/bundle/appimage/$name.AppImage
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
dpkg-deb --info "$deb"
dpkg-deb --contents "$deb"
dpkg-deb -x "$deb" "$tmp/deb"
desktop-file-validate "$tmp/deb/usr/share/applications/TunRay.desktop"
(cd "$tmp" && "$image" --appimage-extract >/dev/null)
for tree in "$tmp/deb" "$tmp/squashfs-root"; do
  if find "$tree" -iname '*.exe' -o -iname '*.dll' | grep -iE '\.(dll|exe)$'; then exit 1; fi
  for bin in "$tree/usr/bin/TunRay" "$tree/usr/bin/tunrayd" "$tree/usr/lib/TunRay/cores/26.11.9/xray"; do
    file "$bin" | grep 'ELF 64-bit'
    readelf -h "$bin" | grep 'X86-64'
    test -x "$bin"
  done
  cmp "$tree/usr/lib/TunRay/cores/26.11.9/xray" core/cores/26.11.9/xray
  cmp "$tree/usr/lib/TunRay/LICENSE" LICENSE
  cmp "$tree/usr/lib/TunRay/THIRD-PARTY-NOTICES.md" THIRD-PARTY-NOTICES.md
done
for bin in "$tmp/deb/usr/bin/"*; do
  ldd "$bin" >"$tmp/deps"
  if grep 'not found' "$tmp/deps"; then exit 1; fi
done
python3 scripts/linux-smoke.py "$tmp/deb/usr/bin/tunrayd"
out=${TUNRAY_DIST:-dist/linux}
mkdir -p "$tmp/TunRay" "$out"
cp -r "$tmp/deb/usr/bin/." "$tmp/deb/usr/lib/TunRay/." docs/linux-port "$tmp/TunRay/"
tar -czf "$out/TunRay_${version}_linux_x86_64.tar.gz" -C "$tmp" TunRay
install -m644 "$deb" "$out"/
install -m755 "$image" "$out"/
cd "$out"
sha256sum "$name.deb" "$name.AppImage" "TunRay_${version}_linux_x86_64.tar.gz" >SHA256SUMS.txt
sha256sum -c SHA256SUMS.txt

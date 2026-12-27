#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(uname -sm) == 'Linux x86_64' ]] || { echo 'Only Linux x86_64 is pinned' >&2; exit 1; }
version=26.11.9
archive=b651f7e1d9966ee2c1b1ee1bf8b52c72771824d3065dce96bbc8bcc19ed95f82
binary=e87bce586acdb9136aa5b1f1d9c8db9f1ea1d145b6d86368c7f6f662f9f6a66d
out=core/cores/$version
mkdir -p "$out"
verify() { printf '%s  %s\n' "$1" "$2" | sha256sum --check --status; }
if [[ -x $out/xray ]] && verify "$binary" "$out/xray"; then exit 0; fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
zip=${XRAY_ARCHIVE:-$tmp/x.zip}
if [[ -z ${XRAY_ARCHIVE:-} ]]; then
  curl --proto '=https' --proto-redir '=https' --retry 3 -fLSs "https://github.com/XTLS/Xray-core/releases/download/v$version/Xray-linux-64.zip" -o "$zip"
fi
verify "$archive" "$zip" || { echo "Invalid Xray archive" >&2; exit 1; }
unzip -p "$zip" xray > "$tmp/xray"
verify "$binary" "$tmp/xray"
install -m755 "$tmp/xray" "$out/xray"

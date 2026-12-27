#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/fetch-cores.sh
export CARGO_TARGET_DIR=$(realpath -m "${CARGO_TARGET_DIR:-ui/src-tauri/target}")
version=$(node -p "require('./ui/src-tauri/tauri.conf.json').version")
(cd ui && npx --no-install tauri build --bundles deb,appimage,rpm -- --locked)
bash scripts/collect-linux.sh "$CARGO_TARGET_DIR/release" "$version"

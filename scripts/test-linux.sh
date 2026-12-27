#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/fetch-cores.sh
python3 -B scripts/test-linux-update.py
(
  cd core
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --locked -- -D warnings
  cargo test --workspace --locked
  cargo build --locked -p vpnd
  bash ../scripts/test-keyring.sh "${CARGO_TARGET_DIR:-target}/debug/tunrayd"
  python3 ../scripts/linux-smoke.py "${CARGO_TARGET_DIR:-target}/debug/tunrayd"
)
cd ui
npm ci
npx tsc -b
node scripts/check-theme.cjs
npx oxlint src
npx vite build

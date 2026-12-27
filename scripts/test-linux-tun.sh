#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
set -euo pipefail
cd "$(dirname "$0")/.."
# Use this Ubuntu host's userspace read-only, with an isolated network and no external links.
docker run --rm --pull=never --network none --cap-add NET_ADMIN --device /dev/net/tun \
  -v /etc/ssl:/etc/ssl:ro -v /usr:/usr:ro -v "$PWD/scripts/test-linux-tun.py:/test/check.py:ro" \
  -v "${CARGO_TARGET_DIR:-$PWD/core/target}/release/tunray-svc:/test/tunray-svc:ro" \
  ubuntu:26.04 /bin/sh -c '/usr/bin/python3 -I /test/check.py; exit $?'

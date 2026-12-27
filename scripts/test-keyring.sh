#!/usr/bin/env bash
# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
# A disposable login keyring on a separate session bus. Never use the desktop keyring.
set -euo pipefail
sandbox=$(mktemp -d)
trap 'rm -rf "$sandbox"' EXIT
export HOME="$sandbox" XDG_RUNTIME_DIR="$sandbox" XDG_DATA_HOME="$sandbox/data" XDG_CONFIG_HOME="$sandbox/config" XDG_CACHE_HOME="$sandbox/cache"
unset GNOME_KEYRING_CONTROL SSH_AUTH_SOCK DISPLAY WAYLAND_DISPLAY
export TEST_DAEMON=$(realpath "$1")
dbus-run-session -- bash -e <<'SESSION'
head -c 36 /dev/urandom | base64 | gnome-keyring-daemon --unlock --components=secrets >/dev/null
python3 - <<'PY'
import os, json, socket, subprocess, time
from pathlib import Path
base = Path(os.environ["HOME"])
folder = base / "data/tunray"
profile = folder / "profiles.json"
sample = "fixture-secret"
folder.mkdir(parents=True, mode=0o700)
profile.write_bytes(b"[]")
(folder / "subscriptions.json").write_bytes(b"[]")
for mode in ["write", "read", "unavailable"]:
    env = os.environ.copy()
    if mode == "unavailable":
        env["DBUS_SESSION_BUS_ADDRESS"] = "unix:path=" + str(base / "missing")
    daemon = subprocess.Popen([env["TEST_DAEMON"]], env=env)
    try:
        for _ in range(100):
            if (base / "tunray/engine.sock").exists():
                break
            time.sleep(.05)
        with socket.socket(socket.AF_UNIX) as sock:
            sock.settimeout(10)
            sock.connect(str(base / "tunray/engine.sock"))
            stream = sock.makefile("rb")

            def rpc(i, **body):
                sock.sendall(json.dumps({"id": i, "req": body}).encode() + b"\n")
                while True:
                    msg = json.loads(stream.readline())
                    if msg.get("id") == i:
                        assert msg["ok"], body["type"]
                        return msg["data"]

            state = rpc(1, type="hello", version=1)
            if mode == "write":
                rpc(2, type="import", source={"from": "text", "text": "trojan://" + sample + "@127.0.0.1:12345#fixture"})
                state = rpc(3, type="get_state")
                original = profile.read_bytes()
                assert original.startswith(b"TunRay-v1")
            assert len(state["servers"]) == (0 if mode == "unavailable" else 1)
            assert profile.read_bytes() == original
            assert all(sample.encode() not in p.read_bytes() for p in folder.rglob("*") if p.is_file())
    finally:
        daemon.terminate()
        assert daemon.wait(timeout=10) == 0
print("Encrypted profile, restart and unavailable Secret Service checks passed")
PY
SESSION

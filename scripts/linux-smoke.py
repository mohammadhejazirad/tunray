#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
"""Exercise real daemon sockets with disposable data and GNOME settings."""
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time


def smoke(exe, base):
    env = dict(os.environ, XDG_RUNTIME_DIR=str(base), XDG_DATA_HOME=str(base / "data α"),
               XDG_CURRENT_DESKTOP="GNOME", GSETTINGS_BACKEND="keyfile",
               XDG_CONFIG_HOME=str(base / "config"))
    sock = base / "tunray/engine.sock"
    sock.parent.mkdir(mode=0o700)
    with socket.socket(socket.AF_UNIX) as stale:
        stale.bind(str(sock))
    daemon = subprocess.Popen([exe], env=env)
    try:
        with socket.socket(socket.AF_UNIX) as client:
            client.settimeout(8)
            for _ in range(100):
                try:
                    client.connect(str(sock))
                    break
                except (ConnectionRefusedError, FileNotFoundError):
                    time.sleep(.05)
            else:
                raise RuntimeError("Engine failed to start")
            assert subprocess.run([exe], env=env, timeout=5, capture_output=True).returncode != 0
            reader = client.makefile("rb")

            def call(number, **req):
                client.sendall(json.dumps(dict(id=number, req=req)).encode() + b"\n")
                while True:
                    reply = json.loads(reader.readline())
                    if reply.get("id") == number:
                        return reply

            assert not call(1, type="hello", version=999)["ok"]
            state = call(2, type="hello", version=1)
            assert state["ok"] and not state["data"]["conn"]["vpn_mode"]
            if not Path(f"/run/tunray-vpn-{os.getuid()}.sock").exists():
                assert not call(3, type="set_vpn_mode", enabled=True)["ok"]
            assert call(4, type="get_state")["ok"]
            client.sendall(b'{"id":5,"req":{"type":"shutdown"}}\n')
            assert daemon.wait(timeout=10) == 0
            assert not sock.exists()
    finally:
        if daemon.poll() is None:
            daemon.kill()
            daemon.wait()
    helper = Path(__file__).resolve().parents[1] / "core/crates/vpn-core/src/gnome_proxy.py"
    proxy = ["/usr/bin/python3", "-I", str(helper), str(base / "journal")]
    setting = ["gsettings", "get", "org.gnome.system.proxy", "mode"]
    before = subprocess.check_output(setting, env=env)
    subprocess.run(proxy + ["23111"], env=env, check=True)
    assert subprocess.check_output(setting, env=env).strip() == b"'manual'"
    subprocess.run(proxy + ["0"], env=env, check=True)
    assert subprocess.check_output(setting, env=env) == before
    subprocess.run(proxy + ["23111"], env=env, check=True)
    subprocess.run(["gsettings", "set", "org.gnome.system.proxy.http", "port", "23112"], env=env, check=True)
    assert subprocess.run(proxy + ["0"], env=env, capture_output=True).returncode != 0
    assert subprocess.check_output(["gsettings", "get", "org.gnome.system.proxy.http", "port"], env=env).strip() == b"23112"


with tempfile.TemporaryDirectory() as tmp:
    smoke(sys.argv[1], Path(tmp))
print("Daemon and isolated GNOME proxy checks passed")

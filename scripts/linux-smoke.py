#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
"""Exercise real daemon sockets with disposable data and desktop proxy settings."""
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
    helper = Path(__file__).resolve().parents[1] / "core/crates/vpn-core/src/linux_proxy.py"
    proxy = ["/usr/bin/python3", "-I", str(helper), str(base / "journal")]
    setting = ["gsettings", "get", "org.gnome.system.proxy", "mode"]
    before = subprocess.check_output(setting, env=env)
    subprocess.run(proxy + ["23111"], env=env, check=True)
    assert subprocess.check_output(setting, env=env).strip() == b"'manual'"
    subprocess.run(proxy + ["0"], env=env, check=True)
    assert subprocess.check_output(setting, env=env) == before
    # Reproduce a disabled desktop proxy whose inactive ports still point at
    # TunRay. Recover on disconnect and on a direct retry with a different port.
    def gset(schema, key, value):
        subprocess.run(["gsettings", "set", "org.gnome.system.proxy" + schema, key, value], env=env, check=True)

    def gget(schema, key):
        return subprocess.check_output(["gsettings", "get", "org.gnome.system.proxy" + schema, key], env=env).strip()

    for schema in (".http", ".https", ".socks"):
        gset(schema, "host", "127.0.0.1")
        gset(schema, "port", "10808")
    for mode, retry in (("none", False), ("none", True), ("auto", True)):
        gset("", "mode", "manual")
        subprocess.run(proxy + ["23111"], env=env, check=True)
        gset("", "mode", mode)
        if retry:
            subprocess.run(proxy + ["23113"], env=env, check=True)
            assert gget("", "mode") == b"'manual'"
            assert gget(".http", "port") == b"23113"
        subprocess.run(proxy + ["0"], env=env, check=True)
        assert not (base / "journal").exists()
        assert gget("", "mode") == repr(mode).encode()
        for schema in (".http", ".https", ".socks"):
            assert gget(schema, "port") == b"10808"
    subprocess.run(proxy + ["23111"], env=env, check=True)
    subprocess.run(["gsettings", "set", "org.gnome.system.proxy.http", "port", "23112"], env=env, check=True)
    assert subprocess.run(proxy + ["0"], env=env, capture_output=True).returncode != 0
    assert subprocess.check_output(["gsettings", "get", "org.gnome.system.proxy.http", "port"], env=env).strip() == b"23112"


def plasma(base):
    version = next((v for v in ("6", "5") if all(
        os.access("/usr/bin/k" + op + "config" + v, os.X_OK)
        for op in ("read", "write"))), None)
    if not version:
        print("Skipping KDE checks because KConfig tools are unavailable")
        return
    env = dict(os.environ, HOME=str(base), XDG_CONFIG_HOME=str(base / "config"),
               XDG_CURRENT_DESKTOP="KDE", XDG_RUNTIME_DIR=str(base))
    helper = Path(__file__).resolve().parents[1] / "core/crates/vpn-core/src/linux_proxy.py"
    journal = base / "journal"

    def change(port, success=True):
        result = subprocess.run(["dbus-run-session", "--", "/usr/bin/python3", "-I",
                                 str(helper), str(journal), str(port)], env=env, capture_output=True)
        assert (result.returncode == 0) == success, result.stderr

    def config(op, key, *args):
        return subprocess.check_output(["/usr/bin/k" + op + "config" + version,
                                        "--file", "kioslaverc", "--group", "Proxy Settings",
                                        "--key", key, *args], env=env).decode().strip()

    config("write", "ProxyType", "2")
    config("write", "httpProxy", "http://old.example 3128")
    config("write", "NoProxyFor", "localhost")
    for port in (23111, 23111, 23112):
        change(port)
        assert config("read", "ProxyType") == "1"
        for key in ("httpProxy", "httpsProxy", "socksProxy"):
            scheme = "socks" if key == "socksProxy" else "http"
            assert config("read", key) == f"{scheme}://127.0.0.1 {port}"
        assert config("read", "NoProxyFor") == "localhost"
    change(0)
    assert not journal.exists()
    assert config("read", "ProxyType") == "2"
    assert config("read", "httpProxy") == "http://old.example 3128"
    assert config("read", "httpsProxy", "--default", "missing") == "missing"
    config("write", "ProxyType", "1")
    change(23111)
    config("write", "ProxyType", "0")
    change(23113)
    assert config("read", "ProxyType") == "1"
    change(0)
    assert not journal.exists()
    assert config("read", "ProxyType") == "0"
    assert config("read", "httpProxy") == "http://old.example 3128"
    config("write", "httpProxy", "http://user@example.org 3128")
    change(23111, success=False)
    assert not journal.exists()
    config("write", "httpProxy", "http://old.example 3128")
    change(23111)
    config("write", "httpProxy", "http://external.example 8123")
    change(0, success=False)
    assert config("read", "httpProxy") == "http://external.example 8123"
    print("Isolated KDE proxy checks passed")


with tempfile.TemporaryDirectory() as tmp:
    plasma(Path(tmp))


with tempfile.TemporaryDirectory() as tmp:
    smoke(sys.argv[1], Path(tmp))
print("Daemon and isolated GNOME proxy checks passed")

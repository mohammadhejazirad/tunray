# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
"""Run only with the disposable, networkless container in test-linux-tun.sh."""
import json
import os
import socket
import subprocess
import time
from pathlib import Path

assert Path("/.dockerenv").exists() and os.listdir("/sys/class/net") == ["lo"]
uid = 1000
service_uid = 60001
runtime = Path("/run/tunray-vpn-1000")
runtime.mkdir()
os.chown(runtime, service_uid, service_uid)
sock = socket.socket(socket.AF_UNIX)
sock.bind("/run/tunray-vpn-1000.sock")
os.chown(sock.getsockname(), uid, uid)
os.chmod(sock.getsockname(), 0o600)
sock.listen()
assert sock.fileno() == 3
sock.set_inheritable(True)
pid = os.fork()
if not pid:
    os.environ.update(LISTEN_PID=str(os.getpid()), LISTEN_FDS="1", RUNTIME_DIRECTORY=str(runtime))
    os.execv("/usr/bin/setpriv", ["setpriv", "--reuid=60001", "--regid=60001", "--clear-groups",
                                  "--inh-caps=+net_admin", "--ambient-caps=+net_admin", "/test/tunray-svc", "1000"])

uuid = "1f9d2b38-5c44-4a33-9a8e-6d2f2a1c7b10"
fixture = {"inbounds": [{"listen": "127.0.0.1", "port": 23451, "protocol": "vless",
                          "settings": {"decryption": "none", "clients": [{"id": uuid}]}}],
           "outbounds": [{"protocol": "freedom", "settings": {"redirect": "127.0.0.1:23452", "finalRules": [{"action": "allow", "ip": ["127.0.0.0/8"]}]}}]}
server = subprocess.Popen(["/usr/lib/TunRay/cores/26.11.9/xray", "run", "-config", "stdin:"],
                          stdin=subprocess.PIPE, user=uid, group=uid)
server.stdin.write(json.dumps(fixture).encode())
server.stdin.close()
http = subprocess.Popen(["python3", "-m", "http.server", "23452", "--bind", "127.0.0.1"], cwd="/tmp", user=uid, group=uid)
Path("/tmp/fixture").write_text("tunray-test")
time.sleep(.4)
# Use ephemeral client and server certificates within the networkless container.
os.chdir("/tmp")
def openssl(*args):
    subprocess.run(["openssl", *args], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


openssl("req", "-x509", "-nodes", "-newkey", "rsa:2048", "-keyout", "ca.key", "-out", "ca.crt", "-days", "1", "-subj", "/CN=CA")
for role in ["server", "client"]:
    openssl("req", "-new", "-nodes", "-newkey", "rsa:2048", "-keyout", role+".key", "-out", role+".csr", "-subj", "/CN="+role)
    openssl("x509", "-req", "-in", role+".csr", "-CA", "ca.crt", "-CAkey", "ca.key", "-CAcreateserial", "-out", role+".crt", "-days", "1")
vpn_config = "client\nnobind\nremote 127.0.0.1 23453 udp\ndata-ciphers-fallback AES-256-GCM\n"
for block, filename in [("ca", "ca.crt"), ("cert", "client.crt"), ("key", "client.key")]:
    vpn_config += f"<{block}>\n{Path(filename).read_text()}</{block}>\n"
ovpn = subprocess.Popen(["/usr/sbin/openvpn", "--dev", "tun-server", "--disable-dco", "--local", "127.0.0.1", "--port", "23453",
                         "--ca", "ca.crt", "--cert", "server.crt", "--key", "server.key", "--dh", "none", "--topology", "subnet",
                         "--push", "redirect-gateway def1", "--push", "dhcp-option DNS 10.77.0.1",
                         "--server", "10.77.0.0", "255.255.255.0", "--verb", "1"])
ready, trigger = os.pipe()
approver = os.fork()
if not approver:
    os.close(trigger)
    assert os.read(ready, 1) == b"1"
    os.environ["PKEXEC_UID"] = str(uid)
    os.execv("/test/tunray-svc", ["tunray-svc", "authorize"])
os.close(ready)
os.setgroups([])
os.setgid(uid)
os.setuid(uid)
client = socket.socket(socket.AF_UNIX)
client.settimeout(30)
client.connect(sock.getsockname())
reader = client.makefile("rb")


def call(op, **args):
    client.sendall(json.dumps({"id": 1, "req": {"type": op, **args}}).encode() + b"\n")
    response = json.loads(reader.readline())
    assert response["ok"], response
    return response["data"]


def get(addr):
    with socket.create_connection((addr, 80), timeout=5) as conn:
        conn.sendall(b"GET /fixture HTTP/1.0\r\nHost: fixture.invalid\r\n\r\n")
        return conn.makefile("rb").read().endswith(b"tunray-test")


profile = {"name": "local", "id": "test", "address": "127.0.0.1", "port": 23451,
           "protocol": {"kind": "vless", "id": uuid, "encryption": "none"},
           "transport": {"kind": "tcp"}, "security": {"kind": "none"}, "extra": {}}
assert call("hello")["elevated"]
try:
    call("start", profile=profile, routing={"mode": "global", "rules": []})
except AssertionError as error:
    assert "Authorize this TunRay session" in str(error)
else:
    raise AssertionError("unapproved Start succeeded")
os.write(trigger, b"1")
assert os.waitpid(approver, 0)[1] == 0
for mode in ["global", "rules"]:
    rules = [{"id": "deny", "match": "198.51.100.11/32", "action": "block"}]
    status = call("start", profile=profile, routing={"mode": mode, "rules": rules}, probe="http://127.0.0.1:23452/fixture")
    assert status["running"] and status["adapter"] == "TunRay"
    assert get("198.51.100.10") and get("2001:db8::10")
    try:
        allowed = get("198.51.100.11")
    except OSError:
        allowed = False
    assert allowed == (mode == "global")
    assert call("stop")["phase"] == "idle"
    assert not Path("/sys/class/net/TunRay").exists()
    for family in ["-4", "-6"]:
        assert b"20266" not in subprocess.check_output(["ip", family, "rule"])
    print(mode, "PASS: IPv4, IPv6, routing and disconnect")

assert ovpn.poll() is None
profile.update(protocol={"kind": "openvpn", "config": vpn_config, "needs_auth": True,
                         "auth": {"username": "fixture", "password": "sample"}}, port=23453, transport={"kind": "udp"})
status = call("start", profile=profile, routing={"mode": "global", "rules": []})
assert status["running"] and status["adapter"] == "TunRay"
assert b"dev TunRay" in subprocess.check_output(["ip", "route", "get", "192.0.2.1"])
assert call("stop")["phase"] == "idle"
assert not Path("/sys/class/net/TunRay").exists()
for family in ["-4", "-6"]:
    assert b"20266" not in subprocess.check_output(["ip", family, "rule"])
print("OpenVPN PASS: authenticated TLS tunnel, routes, cleanup and session reuse")

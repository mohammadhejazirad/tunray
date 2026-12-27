# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
"""Executed by the unprivileged daemon with Python isolated mode."""
import fcntl
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path
from gi.repository import Gio, GLib


class Gnome:
    mode = "global.mode"

    def __init__(self, port):
        root = Gio.Settings.new("org.gnome.system.proxy")
        self.schemas = {"global": root}
        self.target = {"global.mode": "manual", "http.use-authentication": False}
        for name in ("http", "https", "socks"):
            self.schemas[name] = root.get_child(name)
            self.target[name + ".host"] = "127.0.0.1"
            self.target[name + ".port"] = port

    def read(self):
        return {k: self.schemas[n].get_value(field).unpack()
                for k in self.target for n, field in [k.split(".")]}

    def write(self, changes):
        for k, value in changes.items():
            name, field = k.split(".")
            self.schemas[name][field] = value
        Gio.Settings.sync()


class Plasma:
    mode = "ProxyType"

    def __init__(self, port):
        self.version = next((v for v in ("6", "5") if all(
            os.access("/usr/bin/k" + op + "config" + v, os.X_OK)
            for op in ("read", "write"))), None)
        if not self.version:
            sys.exit("Install KDE KConfig tools or choose App ports.")
        self.bus = Gio.bus_get_sync(Gio.BusType.SESSION)
        self.target = {"ProxyType": "1", "httpProxy": f"http://127.0.0.1 {port}",
                       "httpsProxy": f"http://127.0.0.1 {port}", "socksProxy": f"socks://127.0.0.1 {port}"}

    def config(self, op, key, *args):
        tool = "/usr/bin/k" + op + "config" + self.version
        result = subprocess.run([tool, "--file", "kioslaverc", "--group", "Proxy Settings",
                                 "--key", key, *args], capture_output=True, timeout=3)
        if result.returncode:
            sys.exit("KDE refused the proxy settings. Check desktop policy.")
        return result.stdout.decode().removesuffix("\n")

    def read(self):
        absent = "__tunray_missing_key__"
        values = {k: self.config("read", k, "--default", absent) for k in self.target}
        return {k: None if v == absent else v for k, v in values.items()}

    def write(self, changes):
        for k, v in changes.items():
            if v is None:
                self.config("write", k, "--delete")
            else:
                self.config("write", k, "--", v)
        self.bus.emit_signal(None, "/KIO/Scheduler", "org.kde.KIO.Scheduler",
                             "reparseSlaveConfiguration", GLib.Variant("(s)", ("",)))
        self.bus.flush_sync()


def apply(backend, values, expected=None):
    current = backend.read()
    if expected is not None and current != expected:
        sys.exit("Desktop proxy changed during recovery. Try again.")
    changes = {k: v for k, v in values.items() if current[k] != v}
    if changes:
        backend.write(changes)
    if backend.read() != values:
        sys.exit("Desktop refused the proxy settings. Check desktop policy.")


journal = Path(sys.argv[1])
port = int(sys.argv[2])
lock = os.open(journal.parent, os.O_DIRECTORY)
fcntl.flock(lock, fcntl.LOCK_EX)
desktops = os.getenv("XDG_CURRENT_DESKTOP", "").upper().split(":")
selected = Gnome if "GNOME" in desktops else Plasma if "KDE" in desktops else None
if journal.exists():
    # Keep the original GNOME journal format. Recover the previous desktop even
    # after changing sessions. Preserve external edits and unrelated settings.
    before, last = json.loads(journal.read_text())
    backend = Plasma(port) if "ProxyType" in last else Gnome(port)
    if before.keys() != backend.target.keys() or last.keys() != before.keys():
        sys.exit("Invalid proxy recovery data.")
    current = backend.read()
    if current == last and port and type(backend) is selected and last == backend.target:
        sys.exit(0)
    # A user or another client can switch off manual mode while our port is
    # installed. Keep their mode, even when the previous proxy was manual.
    # Recover only the endpoint values that still belong to this transaction.
    restore = before.copy()
    if current[backend.mode] != last[backend.mode]:
        restore[backend.mode] = current[backend.mode]
    if any(current[k] not in (restore[k], last[k]) for k in current):
        sys.exit("Proxy settings changed outside TunRay. Review the desktop proxy settings before restoring.")
    apply(backend, restore, expected=current)
    journal.unlink()
if port:
    if selected is None or not 1 <= port <= 65535:
        sys.exit("System Proxy requires GNOME or KDE Plasma and a valid port.")
    backend = selected(port)
    current = backend.read()
    # Do not put an existing authenticated proxy URL into a journal or KConfig arguments.
    if selected is Plasma and any("@" in (v or "") for v in current.values()):
        sys.exit("KDE has an authenticated proxy. Choose App ports to keep those credentials private.")
    with tempfile.NamedTemporaryFile(mode="w", dir=journal.parent, delete=False) as tmp:
        json.dump([current, backend.target], tmp)
        tmp.flush()
        os.fsync(tmp.fileno())
    os.replace(tmp.name, journal)
    os.fsync(lock)
    try:
        # Set the endpoints before switching to manual mode.
        apply(backend, dict(reversed(backend.target.items())))
    except BaseException:
        apply(backend, current)
        raise

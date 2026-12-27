# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
"""Executed by the unprivileged daemon with Python isolated mode."""
import fcntl
import json
import os
import sys
import tempfile
from pathlib import Path
from gi.repository import Gio

journal = Path(sys.argv[1])
port = int(sys.argv[2])
lock = os.open(journal.parent, os.O_DIRECTORY)
fcntl.flock(lock, fcntl.LOCK_EX)
if not port and not journal.exists():
    sys.exit(0)
if port and "GNOME" not in os.getenv("XDG_CURRENT_DESKTOP", "").upper().split(":"):
    sys.exit("System proxy requires GNOME. Choose App Ports on this desktop.")

root = Gio.Settings.new("org.gnome.system.proxy")
schemas = {name: root.get_child(name) for name in ("http", "https", "socks")}
schemas["global"] = root
target = {"global.mode": "manual", "http.use-authentication": False}
for name in ("http", "https", "socks"):
    target[name + ".host"] = "127.0.0.1"
    target[name + ".port"] = port


def read():
    return {k: schemas[n].get_value(field).unpack()
            for k in target for n, field in [k.split(".")]}


def apply(values):
    for k, value in values.items():
        name, field = k.split(".")
        settings = schemas[name]
        if settings.get_value(field).unpack() != value:
            settings[field] = value
    Gio.Settings.sync()
    if any(read()[k] != v for k, v in values.items()):
        sys.exit("GNOME refused the proxy settings. Check desktop policy.")


current = read()
if journal.exists():
    before, last = json.loads(journal.read_text())
    if current == last and port and last == target:
        sys.exit(0)
    # Refuse to overwrite any external changes.
    changed = {k.split(".")[0] for k in current if current[k] not in (before[k], last[k])}
    if changed:
        sys.exit("Proxy settings changed outside TunRay. Review them in GNOME Settings before restoring.")
    apply(before)
    journal.unlink()
    current = before
if port:
    # Preserve the desktop's ignore-hosts list, PAC URL and saved credentials.
    with tempfile.NamedTemporaryFile(mode="w", dir=journal.parent, delete=False) as tmp:
        json.dump([current, target], tmp)
        tmp.flush()
        os.fsync(tmp.fileno())
    os.replace(tmp.name, journal)
    os.fsync(lock)
    try:
        apply(dict(reversed(target.items())))
    except BaseException:
        apply(current)
        raise

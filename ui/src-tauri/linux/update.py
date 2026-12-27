# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
"""On-demand package updates for the installed Linux build of the fork."""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import urllib.request

REPO = "mohammadhejazirad/tunray"
MAX_BYTES = 160 * 1024 * 1024


def version(value):
    if not re.fullmatch(r"[0-9]{1,6}\.[0-9]{1,6}\.[0-9]{1,6}", value):
        raise ValueError("Invalid version")
    return tuple(map(int, value.split(".")))


def request(url):
    response = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "TunRay Linux updater"}), timeout=30)
    if not response.url.startswith("https://"):
        response.close()
        raise ValueError("Insecure redirect")
    return response


def fetch(asset, tag, dest):
    size = asset["size"]
    if not 0 < size <= MAX_BYTES or not re.fullmatch("sha256:[a-f0-9]{64}", asset["digest"]):
        raise ValueError("Missing package integrity information")
    digest = hashlib.sha256()
    with request(f"https://github.com/{REPO}/releases/download/{tag}/{dest.name}") as stream, dest.open("xb") as out:
        while chunk := stream.read(1024 * 256):
            if out.tell() + len(chunk) > size:
                raise ValueError("Package too large")
            out.write(chunk)
            digest.update(chunk)
        if out.tell() != size or "sha256:" + digest.hexdigest() != asset["digest"]:
            raise ValueError("Package integrity check failed")


def update(current, target):
    with request(f"https://api.github.com/repos/{REPO}/releases/latest") as stream:
        release = json.loads(stream.read(1024 * 1024))
    tag = release["tag_name"]
    latest = tag.removeprefix("v")
    if release["draft"] or release["prerelease"] or tag != "v" + latest:
        raise ValueError("Unexpected release")
    if version(latest) <= version(current):
        return "current"
    if not target:
        return latest
    if latest != target:
        raise ValueError("Release changed")
    if Path("/usr/bin/dpkg-query").is_file() and subprocess.run(
        ["/usr/bin/dpkg-query", "-S", "/usr/bin/TunRay"], capture_output=True
    ).stdout.startswith(b"tun-ray:"):
        name = f"TunRay_{latest}_amd64.deb"
        install = ["/usr/bin/apt-get", "--no-remove", "--yes", "install"]
    elif Path("/usr/bin/dnf").is_file() and subprocess.run(
        ["/usr/bin/rpm", "-qf", "/usr/bin/TunRay"], capture_output=True
    ).returncode == 0:
        name = f"TunRay-{latest}-1.x86_64.rpm"
        install = ["/usr/bin/dnf", "-y", "upgrade"]
    else:
        raise ValueError("A package installation is required")
    asset = next(a for a in release["assets"] if a["name"] == name and a["state"] == "uploaded")
    with tempfile.TemporaryDirectory(prefix="tunray-update-", dir="/var/tmp") as tmp:
        path = Path(tmp) / name
        fetch(asset, tag, path)
        subprocess.run(["/usr/bin/pkexec", "--disable-internal-agent", *install, str(path)],
                       check=True, stdout=subprocess.DEVNULL, stdin=subprocess.DEVNULL)
    return "installed"


if __name__ == "__main__":
    print(update(sys.argv[1], sys.argv[2]))

# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
"""Check update selection and integrity offline without starting an installer."""
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import tempfile
from unittest.mock import patch

source = Path(__file__).resolve().parents[1] / "ui/src-tauri/linux/update.py"
spec = importlib.util.spec_from_file_location("package_update", source)
updater = importlib.util.module_from_spec(spec)
spec.loader.exec_module(updater)
release = {"tag_name": "v0.2.13", "draft": False, "prerelease": False}
with patch.object(updater, "request", lambda url: io.BytesIO(json.dumps(release).encode())):
    assert updater.update("0.2.9", "") == "0.2.13"
    assert updater.update("0.2.13", "") == "current"
    assert updater.update("0.2.14", "") == "current"
    try:
        updater.update("0.2.12", "0.2.14")
    except ValueError:
        pass
    else:
        raise AssertionError("Unexpected target accepted")
asset = {"size": 6, "digest": "sha256:" + hashlib.sha256(b"sample").hexdigest()}
with tempfile.TemporaryDirectory() as tmp:
    for index, content in enumerate([b"sample", b"spoilt", b"short", b"toolong"]):
        with patch.object(updater, "request", return_value=io.BytesIO(content)):
            dest = Path(tmp) / str(index)
            try:
                updater.fetch(asset, "v0.2.13", dest)
            except ValueError:
                assert index != 0
            else:
                assert index == 0 and dest.read_bytes() == b"sample"
print("Linux package checks passed")

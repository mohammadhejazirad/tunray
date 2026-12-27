# SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
# Copyright 2026 Mahan Imanian. See LICENSE.
"""Use libsecret over the user's session bus. Only opaque IDs enter argv."""
import sys
import gi

gi.require_version("Secret", "1")
from gi.repository import Secret

schema = Secret.Schema.new("app.tunray.desktop.Secret", Secret.SchemaFlags.NONE,
                           {"id": Secret.SchemaAttributeType.STRING})
attributes = {"id": sys.argv[2]}
if sys.argv[1] == "store":
    value = sys.stdin.buffer.read().decode("utf-8")
    if not Secret.password_store_sync(schema, attributes, Secret.COLLECTION_DEFAULT,
                                      "TunRay", value, None):
        sys.exit(1)
else:
    value = Secret.password_lookup_sync(schema, attributes, None)
    if value is None:
        sys.exit(1)
    sys.stdout.buffer.write(value.encode("utf-8"))

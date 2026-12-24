"""Checksums and atomic writes."""

import hashlib
import os


def digest(path):
    with open(path, "rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def replace(path, write):
    """Let write(temporary) create the content, then move it to path in one step."""
    temporary = path.with_name(f"partial-{path.name}")
    write(temporary)
    os.replace(temporary, path)

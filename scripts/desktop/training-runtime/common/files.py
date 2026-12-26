"""Checksums, atomic writes and shared copies."""

import hashlib
import os
import shutil
from contextlib import contextmanager


def sha256(path):
    with open(path, "rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


@contextmanager
def replacing(target):
    """Yield a temporary path that takes the place of target only after a complete write.

    The temporary name keeps the suffix, because MLX and NumPy append theirs to any other name.
    """
    target.parent.mkdir(parents=True, exist_ok=True)
    temporary = target.with_name(f"partial-{target.name}")
    temporary.unlink(missing_ok=True)
    try:
        yield temporary
        with open(temporary, "rb+") as file:
            os.fsync(file.fileno())
        os.replace(temporary, target)
    finally:
        temporary.unlink(missing_ok=True)


def share(source, target):
    """Give a finished file a second place without using its space twice, where the disk allows it."""
    with replacing(target) as temporary:
        try:
            os.link(source, temporary)
        except OSError:
            shutil.copyfile(source, temporary)

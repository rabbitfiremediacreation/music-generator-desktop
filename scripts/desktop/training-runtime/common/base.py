"""The pinned base weights of a trainer, described by its base.json."""

import json
from pathlib import Path

from common import files
from common.events import TrainingError


def load_release(folder):
    """Read the base.json next to a trainer's modules."""
    return json.loads((Path(folder) / "base.json").read_text(encoding="utf-8"))


def verify(release, folder):
    """Accept only the reviewed release, because an adapter fits no other base."""
    paths = {folder / name: pin for name, pin in release["files"].items()}
    if not all(path.is_file() for path in paths):
        raise TrainingError("base_missing")
    for path, pin in paths.items():
        if path.stat().st_size != pin["bytes"] or files.sha256(path) != pin["sha256"]:
            raise TrainingError("base_mismatch")

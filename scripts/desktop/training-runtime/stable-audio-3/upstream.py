"""Access to the pinned official MLX trainer next to this runner."""

import importlib
import sys
from pathlib import Path

from common.base import load_release
from common.events import TrainingError

FOLDER = Path(__file__).resolve().parent
RELEASE = load_release(FOLDER)
ROOT = FOLDER / "upstream" / "optimized" / "mlx"


def connect():
    """Make the trainer importable. It computes on Metal only."""
    import mlx.core as mx

    if not mx.metal.is_available():
        raise TrainingError("accelerator_missing")
    for folder in (ROOT, ROOT / "scripts"):
        sys.path.insert(0, str(folder))


def read_weights_from(base):
    """Replace the trainer's own lookup, which would download missing files."""
    module("weights").ensure_local = lambda file, **_: base / Path(file).name


def module(name):
    return importlib.import_module(name)

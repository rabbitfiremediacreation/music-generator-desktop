"""Access to the pinned official MLX trainer next to this runner."""

import importlib
import sys
from pathlib import Path

from events import TrainingError

ROOT = Path(__file__).resolve().parent / "upstream" / "optimized" / "mlx"
WEIGHTS = ("dit_sm-music-base_f16.npz", "same_s_encoder_f32.npz", "t5gemma_f16.npz")


def connect(base):
    """Make the trainer read its weights from base. Its own lookup would download missing files."""
    if not all((base / name).is_file() for name in WEIGHTS):
        raise TrainingError("base_missing")
    for folder in (ROOT, ROOT / "scripts"):
        sys.path.insert(0, str(folder))
    module("weights").ensure_local = lambda file, **_: base / Path(file).name


def module(name):
    return importlib.import_module(name)

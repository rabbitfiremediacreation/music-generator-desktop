"""What a run needs to continue besides the adapter of its last checkpoint. Only the latest is kept."""

from common import files

FILE = "checkpoint.pt"


def save(folder, state):
    import torch

    with files.replacing(folder / FILE) as temporary:
        torch.save(state, temporary)


def load(folder):
    """Return the saved state, or nothing for a new run."""
    import torch

    path = folder / FILE
    return torch.load(path, map_location="cpu", weights_only=True) if path.is_file() else None

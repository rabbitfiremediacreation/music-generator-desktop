"""The accelerator of this computer and the memory a run needed."""

import sys

from common.events import TrainingError
from common.memory import peak_footprint


def accelerator():
    import torch

    for name, backend in (("cuda", torch.cuda), ("mps", torch.backends.mps)):
        if backend.is_available():
            return torch.device(name)
    raise TrainingError("accelerator_missing")


def release_memory(device):
    """Return buffers the allocator keeps for reuse. Songs of many lengths would pile them up."""
    import torch

    getattr(torch, device.type).empty_cache()


def peak_memory():
    """Return the highest memory of this process in bytes: unified on macOS, graphics memory elsewhere."""
    if sys.platform == "darwin":
        return peak_footprint()
    import torch

    return torch.cuda.max_memory_reserved()

"""The accelerator of this computer and the memory a run needed."""

import ctypes
import os
import sys

from events import TrainingError

RUSAGE_INFO_V4 = 4
LIFETIME_PEAK_FOOTPRINT = 28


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


class _ResourceUsage(ctypes.Structure):
    """The kernel's rusage_info_v4: an identifier followed by plain counters."""

    _fields_ = [("uuid", ctypes.c_uint8 * 16), ("counters", ctypes.c_uint64 * 34)]


def _peak_footprint():
    """Return the value Activity Monitor calls memory. Metal buffers share it with the process."""
    usage = _ResourceUsage()
    if ctypes.CDLL(None).proc_pid_rusage(os.getpid(), RUSAGE_INFO_V4, ctypes.byref(usage)):
        raise OSError("proc_pid_rusage failed")
    return usage.counters[LIFETIME_PEAK_FOOTPRINT]


def peak_memory():
    """Return the highest memory of this process in bytes: unified on macOS, graphics memory elsewhere."""
    if sys.platform == "darwin":
        return _peak_footprint()
    import torch

    return torch.cuda.max_memory_reserved()

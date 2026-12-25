"""The memory a run needed."""

import ctypes
import os

RUSAGE_INFO_V4 = 4
COUNTERS = 35
LIFETIME_PEAK_FOOTPRINT = 28


class _ResourceUsage(ctypes.Structure):
    """The kernel's rusage_info_v4: an identifier followed by plain counters.

    The kernel fills all of them. A shorter structure would let it write into foreign memory.
    """

    _fields_ = [("uuid", ctypes.c_uint8 * 16), ("counters", ctypes.c_uint64 * COUNTERS)]


def peak_footprint():
    """Return the peak of what Activity Monitor calls memory. On macOS it includes Metal buffers."""
    usage = _ResourceUsage()
    if ctypes.CDLL(None).proc_pid_rusage(os.getpid(), RUSAGE_INFO_V4, ctypes.byref(usage)):
        raise OSError("proc_pid_rusage failed")
    return usage.counters[LIFETIME_PEAK_FOOTPRINT]

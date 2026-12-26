"""Translate the progress bar of the official trainer into events and stop it between two steps."""

import io
import math
import re
import sys

from common import stop
from common.events import TrainingError, progress

# Upstream keeps this format stable because the underfit dashboard reads it as well.
STEP = re.compile(r"Step (\d+), Epoch .*train/loss=([^,\]]+)")


class ProgressStream(io.TextIOBase):
    """Receives the trainer's stdout. Everything but the progress bar continues to stderr."""

    def __init__(self, completed, total):
        self._completed = completed
        self._total = total

    def write(self, text):
        if not text.startswith("\r"):
            return sys.stderr.write(text)
        stop.defer()
        match = STEP.search(text)
        if match and int(match[1]) > self._completed:
            self._advance(int(match[1]), float(match[2]))
        return len(text)

    def _advance(self, step, loss):
        """The trainer answers an interrupt after a finished step with a final checkpoint."""
        if not math.isfinite(loss):
            raise TrainingError("training_diverged")
        self._completed = step
        progress("train", step, self._total, loss=loss)
        if stop.requested():
            raise KeyboardInterrupt

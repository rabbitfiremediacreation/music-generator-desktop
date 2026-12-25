"""Seconds spent in each phase."""

import time


class Stopwatch:
    def __init__(self):
        self.seconds = {}
        self._last = time.monotonic()

    def lap(self, phase):
        now = time.monotonic()
        self.seconds[phase] = round(now - self._last, 3)
        self._last = now

"""Events for the app: one JSON object per line on stdout. Logs belong on stderr."""

import json
import sys


class TrainingError(Exception):
    """A failure the app can name. The code is a snake_case message key."""

    def __init__(self, code):
        super().__init__(code)
        self.code = code


def report(kind, **fields):
    """Write to the original stdout, also while the trainer's own output is redirected."""
    print(json.dumps({"type": kind, **fields}, allow_nan=False), file=sys.__stdout__, flush=True)

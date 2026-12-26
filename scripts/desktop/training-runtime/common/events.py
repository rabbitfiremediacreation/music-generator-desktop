"""Newline-delimited JSON events for the app. Everything else belongs to the log on stderr."""

import contextlib
import json
import os
import sys

_stream = sys.stdout


class TrainingError(Exception):
    """A failure the app can explain. The code and the index of the song are part of the contract."""

    def __init__(self, code, item=None):
        super().__init__(code)
        self.code = code
        self.item = item


def claim_stdout():
    """Reserve stdout for events, so that prints of imported libraries end up in the log."""
    global _stream
    _stream = os.fdopen(os.dup(1), "w", encoding="utf-8")
    os.dup2(2, 1)


def report(kind, **fields):
    """Send an event. If the app is gone, nobody hears it, but the last step still has to be saved."""
    event = json.dumps({"type": kind, **fields}, allow_nan=False)
    with contextlib.suppress(OSError):
        print(event, file=_stream, flush=True)


def progress(phase, completed, total, **fields):
    report("progress", phase=phase, completed=completed, total=total, **fields)


def failure(error):
    """Report a known failure."""
    report("error", code=error.code, **({} if error.item is None else {"item": error.item}))

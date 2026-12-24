"""Stop requests from the app. Work ends at the next safe point instead of in the middle of a write."""

import os
import signal
import sys
import threading

EXIT_CODE = 128 + signal.SIGTERM

_requested = threading.Event()


class Stopped(Exception):
    """The app asked the runner to stop."""


def request(*_):
    _requested.set()


def requested():
    return _requested.is_set()


def check():
    if requested():
        raise Stopped


def _wait_for_pipe_closure():
    if sys.platform == "win32":
        from _winapi import PeekNamedPipe
        from msvcrt import get_osfhandle
        from time import sleep

        # A blocking CRT read on stdin can deadlock native module imports on Windows.
        try:
            handle = get_osfhandle(0)
            while not PeekNamedPipe(handle)[0]:
                sleep(0.1)
        except OSError:
            pass
    else:
        os.read(0, 1)


def _watch_parent():
    _wait_for_pipe_closure()
    request()


def listen():
    """Honor SIGTERM and, if the app holds a lifeline pipe, its closure."""
    signal.signal(signal.SIGTERM, request)
    if os.environ.get("MUSIC_TRAINING_LIFELINE") == "1":
        threading.Thread(target=_watch_parent, daemon=True).start()

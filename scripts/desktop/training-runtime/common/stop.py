"""Stop requests from the app.

Before training a stop ends the work at once: files are replaced atomically and nothing is lost.
During training it waits until the running step is finished and saved.
"""

import _thread
import os
import signal
import sys
import threading

EXIT_CODE = 128 + signal.SIGTERM

_requested = threading.Event()
_deferred = False


class Stopped(BaseException):
    """The app asked the runner to stop. Libraries that swallow every Exception must not catch it."""


def requested():
    return _requested.is_set()


def check():
    if requested():
        raise Stopped


def defer():
    """Leave it to the training loop from now on to notice a stop after a finished step."""
    global _deferred
    _deferred = True


def _handle(*_):
    _requested.set()
    if not _deferred:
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
    """Treat the closed lifeline like SIGTERM, which Windows cannot send."""
    _wait_for_pipe_closure()
    _thread.interrupt_main(signal.SIGTERM)


def listen():
    """Honor SIGTERM and, if the app holds a lifeline pipe, its closure."""
    global _deferred
    _requested.clear()
    _deferred = False
    signal.signal(signal.SIGTERM, _handle)
    if os.environ.get("MUSIC_TRAINING_LIFELINE") == "1":
        threading.Thread(target=_watch_parent, daemon=True).start()

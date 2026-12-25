"""The command line of every runner: `probe` and `train <request.json>`."""

import os
import sys
import traceback

from common import events, stop
from common.events import TrainingError
from common.request import load_request

# Phrases of PyTorch, CUDA, Metal and MLX.
MEMORY_FAILURES = ("out of memory", "insufficient memory", "attempting to allocate", "unable to allocate")


def _known(error):
    """Name an unexpected failure. Its text can contain private paths and only belongs to the log."""
    text = str(error).lower()
    exhausted = isinstance(error, MemoryError) or any(phrase in text for phrase in MEMORY_FAILURES)
    return TrainingError("out_of_memory" if exhausted else "training_failed")


def _dispatch(arguments, train, probe):
    match arguments:
        case ["probe"]:
            probe()
        case ["train", path]:
            train(load_request(path))
        case _:
            raise TrainingError("invalid_request")


def run(arguments, train, probe):
    """Run a command and return its exit code. A stop is neither a result nor an error."""
    try:
        stop.listen()
        _dispatch(arguments, train, probe)
        return 0
    except stop.Stopped:
        return stop.EXIT_CODE
    except Exception as error:
        traceback.print_exc()
        events.failure(error if isinstance(error, TrainingError) else _known(error))
        return 1


def leave(code):
    """Exit without dismantling Python: the native libraries can crash there after a finished run."""
    sys.stderr.flush()
    os._exit(code)


def main(train, probe):
    events.claim_stdout()
    leave(run(sys.argv[1:], train, probe))

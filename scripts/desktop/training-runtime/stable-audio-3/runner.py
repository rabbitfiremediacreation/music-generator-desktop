"""Train a Stable Audio 3 Small Music LoRA from one JSON request."""

import os
import signal
import sys
import threading
import time
import traceback
from dataclasses import asdict
from pathlib import Path

# Isolated Python excludes the script directory.
sys.path.insert(0, str(Path(__file__).resolve().parent))

import export  # noqa: E402
import files  # noqa: E402
import latent_cache  # noqa: E402
import request  # noqa: E402
import training  # noqa: E402
import upstream  # noqa: E402
from checkpoints import Checkpoints  # noqa: E402
from events import TrainingError, report  # noqa: E402


class Stopwatch:
    """Seconds per phase."""

    def __init__(self):
        self.seconds = {}
        self._start = time.monotonic()

    def lap(self, phase):
        now = time.monotonic()
        self.seconds[phase] = round(now - self._start, 1)
        self._start = now


def train(path):
    import mlx.core as mx

    job, watch = request.load(path), Stopwatch()
    upstream.connect(job.base)
    entries = latent_cache.keys(job.items)
    checkpoints = Checkpoints(job.work / "checkpoints")
    checkpoints.bind({
        "base": {name: files.digest(job.base / name) for name in upstream.WEIGHTS},
        "items": sorted(entries),
        "options": asdict(job.options),
    })
    watch.lap("prepare")

    dataset = job.work / "cache"
    latent_cache.fill(dataset, entries, latent_cache.Encoder())
    cache_peak = mx.get_peak_memory()
    mx.clear_cache()
    watch.lap("cache")

    training.run(job.options, dataset, job.work, latent_cache.longest(dataset), checkpoints)
    watch.lap("train")

    step, checkpoint = checkpoints.latest() or (0, None)
    if step < job.options.steps:
        raise KeyboardInterrupt
    report(
        "result", **export.export(checkpoint, job.output),
        peak_memory_bytes=max(cache_peak, mx.get_peak_memory()), seconds=watch.seconds,
    )


def interrupt(*_):
    """The trainer answers an interrupt with a final checkpoint."""
    raise KeyboardInterrupt


def watch_parent():
    """Stop like on SIGTERM when the app closes its lifeline pipe."""
    os.read(0, 1)
    os.kill(os.getpid(), signal.SIGTERM)


def main(arguments):
    signal.signal(signal.SIGTERM, interrupt)
    if os.environ.get("MUSIC_TRAINING_LIFELINE") == "1":
        threading.Thread(target=watch_parent, daemon=True).start()
    try:
        command, path = arguments
        if command != "train":
            raise TrainingError("unknown_command")
        train(path)
    except KeyboardInterrupt:
        report("error", code="cancelled")
        return 1
    except TrainingError as error:
        traceback.print_exc()
        report("error", code=error.code)
        return 1
    except Exception:
        traceback.print_exc()
        report("error", code="training_failed")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

"""Train an ACE-Step LoRA from a request file and report the progress as JSON lines."""

import os
import sys
import time
import traceback
from pathlib import Path

# Isolated Python excludes the script directory, which holds the modules of this runner.
sys.path.insert(0, str(Path(__file__).resolve().parent))

import events
import stop
from events import TrainingError, progress, report

OFFLINE = {
    "HF_HUB_OFFLINE": "1",
    "TRANSFORMERS_OFFLINE": "1",
    "HF_HUB_DISABLE_TELEMETRY": "1",
    "DIFFUSERS_OFFLINE": "1",
}


class Stopwatch:
    """Seconds spent in each phase of this process."""

    def __init__(self):
        self.seconds = {}
        self.last = time.monotonic()

    def lap(self, phase):
        now = time.monotonic()
        self.seconds[phase] = round(now - self.last, 3)
        self.last = now


def identify(request):
    """Return the cache key of every song."""
    import base
    import cache

    total = len(request.items)
    progress("prepare", 0, total)
    base.verify(request.base)
    keys = []
    for item in request.items:
        stop.check()
        try:
            keys.append(cache.key(item, request.trigger))
        except OSError as error:
            raise TrainingError("audio_unreadable", item=len(keys)) from error
        progress("prepare", len(keys), total)
    return keys


def fill(cache, request, keys, model):
    """Encode the songs that are not cached yet."""
    from conditioning import Conditioner
    from device import release_memory

    total = len(keys)
    missing = [index for index, key in enumerate(keys) if key not in cache]
    progress("cache", total - len(missing), total)
    if not missing:
        return
    conditioner = Conditioner(request.base, model)
    for done, index in enumerate(missing, total - len(missing) + 1):
        stop.check()
        try:
            cache.store(keys[index], conditioner.encode(request.items[index], request.trigger))
        except TrainingError as error:
            raise TrainingError(error.code, item=index) from error
        release_memory(model.device)
        progress("cache", done, total)


def train(path):
    from request import load_request

    request = load_request(path)

    import adapter
    import base
    from cache import Cache
    from checkpoint import Checkpoint, fingerprint
    from device import accelerator, peak_memory

    watch = Stopwatch()
    keys = identify(request)
    checkpoint = Checkpoint(request.work, fingerprint(keys, request.options))
    saved = checkpoint.load()
    device = accelerator()
    watch.lap("prepare")

    import torch

    import training

    stop.check()
    model = base.load_model(request.base, device, torch.bfloat16)
    cache = Cache(request.work / "cache")
    fill(cache, request, keys, model)
    watch.lap("cache")

    trainer = training.Trainer(model, request.options, device)
    if saved:
        trainer.restore(saved)
        del saved
    training.run(trainer, checkpoint, lambda index: cache.load(keys[index]), len(keys))
    weights, config = adapter.export(trainer.decoder, request.output)
    watch.lap("train")
    report("result", weights=str(weights), config=str(config), peak_memory_bytes=peak_memory(), seconds=watch.seconds)


def probe():
    """Check that the runtime is complete and has an accelerator."""
    import peft
    import torch
    from acestep.models.sft.modeling_acestep_v15_base import AceStepConditionGenerationModel
    from acestep.training_v2.fixed_lora_module import FixedLoRAModule

    import base
    from device import accelerator

    assert callable(FixedLoRAModule) and callable(AceStepConditionGenerationModel)
    report("probe", base=base.RELEASE["revision"], device=accelerator().type, torch=torch.__version__, peft=peft.__version__)


COMMANDS = {"train": train, "probe": probe}


def main(command, *arguments):
    """Run a command. Known failures become an error code, their cause goes to the log."""
    os.environ.update(OFFLINE)
    events.claim_stdout()
    stop.listen()
    try:
        COMMANDS[command](*arguments)
        return 0
    except stop.Stopped:
        return stop.EXIT_CODE
    except TrainingError as error:
        traceback.print_exc()
        report("error", code=error.code, **error.details)
    except Exception as error:
        traceback.print_exc()
        report("error", code="out_of_memory" if "out of memory" in str(error).lower() else "training_failed")
    return 1


def leave(code):
    """Exit without dismantling Python: the native libraries can crash there after a finished run."""
    sys.stderr.flush()
    os._exit(code)


if __name__ == "__main__":
    leave(main(*sys.argv[1:]))

"""Train an ACE-Step LoRA from a request file and report the progress as JSON lines."""

import os
import sys
from pathlib import Path

# Isolated Python excludes the script directory. The folder `common` lies next to it.
sys.path[:0] = map(str, Path(__file__).resolve().parents[:2])

from common import cli, songs  # noqa: E402
from common.checkpoints import Checkpoints  # noqa: E402
from common.events import report  # noqa: E402
from common.stopwatch import Stopwatch  # noqa: E402

OFFLINE = {
    "HF_HUB_OFFLINE": "1",
    "TRANSFORMERS_OFFLINE": "1",
    "HF_HUB_DISABLE_TELEMETRY": "1",
    "DIFFUSERS_OFFLINE": "1",
}


def train(request):
    from cache import Cache, describe
    from device import accelerator, peak_memory
    from model import RELEASE, load_model

    watch = Stopwatch()
    keys = songs.identify(request, RELEASE, lambda item: describe(item, request.trigger))
    checkpoints = Checkpoints(request.work)
    checkpoints.bind(RELEASE, keys, request.options)
    device = accelerator()
    watch.lap("prepare")

    import torch

    import training
    from conditioning import Conditioner

    model = load_model(request.base, device, torch.bfloat16)
    cache = Cache(request.work / "cache")
    songs.fill(cache, request.items, keys, lambda: Conditioner(request.base, model, request.trigger))
    watch.lap("cache")

    trainer = training.Trainer(model, request.options, device)
    trainer.restore(checkpoints)
    training.run(trainer, checkpoints, lambda index: cache.load(keys[index]), len(keys))
    watch.lap("train")

    adapter = checkpoints.publish(trainer.completed, request.output)
    report("result", **adapter, peak_memory_bytes=peak_memory(), seconds=watch.seconds)


def probe():
    """Check that the runtime is complete and has an accelerator."""
    import peft
    import torch
    from acestep.models.sft.modeling_acestep_v15_base import AceStepConditionGenerationModel
    from acestep.training_v2.fixed_lora_module import FixedLoRAModule

    from device import accelerator
    from model import RELEASE

    assert callable(FixedLoRAModule) and callable(AceStepConditionGenerationModel)
    versions = {"torch": torch.__version__, "peft": peft.__version__}
    report("probe", base=RELEASE["revision"], device=accelerator().type, versions=versions)


if __name__ == "__main__":
    os.environ.update(OFFLINE)
    cli.main(train, probe)

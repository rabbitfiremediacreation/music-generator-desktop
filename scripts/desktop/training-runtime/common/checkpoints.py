"""Checkpoints of one training run. Each one is a usable adapter, so that users can compare them by ear."""

import json
from contextlib import contextmanager
from dataclasses import asdict

from common import files
from common.events import TrainingError, report

WEIGHTS = "adapter_model.safetensors"
CONFIG = "adapter_config.json"


class Checkpoints:
    """Everything to continue a run lives in one folder. Deleting it starts over and keeps the cache."""

    def __init__(self, work):
        self.folder = work / "checkpoints"

    def bind(self, release, keys, options):
        """Record what is being trained. Existing checkpoints only continue with the same inputs."""
        identity = {"base": release["revision"], "items": keys, "options": asdict(options)}
        record = self.folder / "fingerprint.json"
        if self.latest() and json.loads(record.read_text(encoding="utf-8")) != identity:
            raise TrainingError("checkpoint_mismatch")
        with files.replacing(record) as temporary:
            temporary.write_text(json.dumps(identity), encoding="utf-8")

    def step(self, number):
        return self.folder / f"step-{number}"

    def latest(self):
        """Return the highest saved step, or 0. The weights are written last and complete an adapter."""
        saved = (path.parent.name for path in self.folder.glob(f"step-*/{WEIGHTS}"))
        return max((int(name.removeprefix("step-")) for name in saved), default=0)

    @contextmanager
    def saving(self, number):
        """Yield the folder of a step and announce it once everything is written."""
        folder = self.step(number)
        yield folder
        report("checkpoint", step=number, folder=str(folder))

    def publish(self, number, output):
        """Hand a checkpoint over as the result."""
        for name in (CONFIG, WEIGHTS):
            files.share(self.step(number) / name, output / name)
        return {"weights": str(output / WEIGHTS), "config": str(output / CONFIG)}

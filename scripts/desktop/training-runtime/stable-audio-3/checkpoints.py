"""Checkpoints of one training job and the inputs they belong to."""

import json

import files
from events import TrainingError, report


class Checkpoints:
    def __init__(self, folder):
        self._folder = folder

    def bind(self, fingerprint):
        """Record what is being trained. Existing checkpoints only continue with the same inputs."""
        self._folder.mkdir(parents=True, exist_ok=True)
        record = self._folder / "fingerprint.json"
        if self.latest() and json.loads(record.read_text(encoding="utf-8")) != fingerprint:
            raise TrainingError("checkpoint_mismatch")
        files.replace(record, lambda path: path.write_text(json.dumps(fingerprint), encoding="utf-8"))

    def latest(self):
        """Return the step and file of the newest checkpoint, or nothing."""
        saved = ((int(path.stem.removeprefix("step-")), path) for path in self._folder.glob("step-*.safetensors"))
        return max(saved, default=None)

    def save(self, step, write):
        files.replace(self._folder / f"step-{step}.safetensors", write)
        report("checkpoint", step=step)

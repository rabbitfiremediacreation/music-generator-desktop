"""The latest resumable state of one training run."""

import hashlib
import json
from dataclasses import asdict

import base
import files
from events import TrainingError

FILE = "checkpoint.pt"


def fingerprint(keys, options):
    identity = {"base": base.RELEASE["revision"], "items": keys, "options": asdict(options)}
    return hashlib.sha256(json.dumps(identity, sort_keys=True).encode()).hexdigest()


class Checkpoint:
    def __init__(self, work, identity):
        self.path = work / FILE
        self.identity = identity

    def save(self, state):
        import torch

        with files.replacing(self.path) as temporary:
            torch.save({"fingerprint": self.identity, **state}, temporary)

    def load(self):
        """Return the saved state, or nothing for a new run. A different run is never overwritten."""
        import torch

        if not self.path.is_file():
            return None
        state = torch.load(self.path, map_location="cpu", weights_only=True)
        if state["fingerprint"] != self.identity:
            raise TrainingError("checkpoint_mismatch")
        return state

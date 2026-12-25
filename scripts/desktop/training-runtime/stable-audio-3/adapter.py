"""The trainer's adapter file with its configuration next to it, as in the app's adapter folders."""

import json
import struct

from common import files
from common.checkpoints import CONFIG, WEIGHTS


def _embedded_config(weights):
    """Read the configuration the trainer embeds in the Safetensors header."""
    with open(weights, "rb") as file:
        (size,) = struct.unpack("<Q", file.read(8))
        return json.loads(json.loads(file.read(size))["__metadata__"]["lora_config"])


def save(folder, write):
    """Let write(path) create the weights. They appear last, because they complete an adapter."""
    with files.replacing(folder / WEIGHTS) as weights:
        write(weights)
        with files.replacing(folder / CONFIG) as config:
            config.write_text(json.dumps(_embedded_config(weights), indent=2), encoding="utf-8")

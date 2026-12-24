"""Hand the finished adapter over in the layout of the app's adapter folders."""

import json
import shutil
import struct

import files


def lora_config(weights):
    """Read the configuration the trainer embeds in the Safetensors header."""
    with open(weights, "rb") as file:
        (size,) = struct.unpack("<Q", file.read(8))
        return json.loads(json.loads(file.read(size))["__metadata__"]["lora_config"])


def export(checkpoint, output):
    output.mkdir(parents=True, exist_ok=True)
    weights, config = output / "adapter_model.safetensors", output / "adapter_config.json"
    text = json.dumps(lora_config(checkpoint), indent=2)
    files.replace(config, lambda path: path.write_text(text, encoding="utf-8"))
    files.replace(weights, lambda path: shutil.copyfile(checkpoint, path))
    return {"weights": str(weights), "config": str(config)}

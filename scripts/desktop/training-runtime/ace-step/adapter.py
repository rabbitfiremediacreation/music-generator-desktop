"""Export in the PEFT layout that the app installs and the engine merges."""

import json

import base
import files

CONFIG = "adapter_config.json"
WEIGHTS = "adapter_model.safetensors"


def export(decoder, output):
    """Write the adapter and name its exact base, on which the app matches the model family."""
    from peft import get_peft_model_state_dict
    from safetensors.torch import save_file

    config = decoder.peft_config["default"].to_dict() | {
        "base_model_name_or_path": base.RELEASE["repository"],
        "revision": base.RELEASE["revision"],
        "inference_mode": True,
    }
    config["target_modules"] = sorted(config["target_modules"])
    weights = {name: tensor.cpu().contiguous() for name, tensor in get_peft_model_state_dict(decoder).items()}
    with files.replacing(output / WEIGHTS) as temporary:
        save_file(weights, temporary, metadata={"format": "pt"})
    with files.replacing(output / CONFIG) as temporary:
        temporary.write_text(json.dumps(config, indent=2, sort_keys=True), encoding="utf-8")
    return output / WEIGHTS, output / CONFIG

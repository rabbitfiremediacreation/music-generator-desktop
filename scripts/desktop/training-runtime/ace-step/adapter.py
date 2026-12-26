"""The adapter in the PEFT layout that the app installs and the engine merges."""

import json

from common import files
from common.checkpoints import CONFIG, WEIGHTS
from common.events import TrainingError
from model import RELEASE


def save(decoder, folder):
    """Write the adapter and name its exact base, on which the app matches the model family."""
    from peft import get_peft_model_state_dict
    from safetensors.torch import save_file

    config = decoder.peft_config["default"].to_dict() | {
        "base_model_name_or_path": RELEASE["repository"],
        "revision": RELEASE["revision"],
        "inference_mode": True,
    }
    config["target_modules"] = sorted(config["target_modules"])
    weights = {name: tensor.cpu().contiguous() for name, tensor in get_peft_model_state_dict(decoder).items()}
    with files.replacing(folder / CONFIG) as temporary:
        temporary.write_text(json.dumps(config, indent=2, sort_keys=True), encoding="utf-8")
    with files.replacing(folder / WEIGHTS) as temporary:
        save_file(weights, temporary, metadata={"format": "pt"})


def restore(decoder, folder):
    """Continue with the exact weights of a saved adapter. PEFT itself ignores names that do not fit."""
    from peft import get_peft_model_state_dict, set_peft_model_state_dict
    from safetensors.torch import load_file

    weights = load_file(folder / WEIGHTS)
    if weights.keys() != get_peft_model_state_dict(decoder).keys():
        raise TrainingError("checkpoint_mismatch")
    set_peft_model_state_dict(decoder, weights)

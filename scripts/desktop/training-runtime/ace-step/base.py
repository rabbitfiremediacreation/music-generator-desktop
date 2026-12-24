"""The pinned trainable weights and their loaders."""

import json
from pathlib import Path

import files
import stop
from events import TrainingError

RELEASE = json.loads(Path(__file__).with_name("base.json").read_text(encoding="utf-8"))
FAMILY = RELEASE["family"]


def verify(folder):
    """Accept only the reviewed release, because an adapter fits no other base."""
    for name, pin in RELEASE["files"].items():
        stop.check()
        path = folder / name
        if not path.is_file():
            raise TrainingError("base_missing")
        if path.stat().st_size != pin["bytes"] or files.sha256(path) != pin["sha256"]:
            raise TrainingError("base_mismatch")


def load_model(folder, device, dtype):
    """Load the frozen model with the trainer's own class instead of code from the weights folder."""
    from acestep.models.sft.modeling_acestep_v15_base import AceStepConditionGenerationModel

    model = AceStepConditionGenerationModel.from_pretrained(
        folder / FAMILY, use_safetensors=True, local_files_only=True, attn_implementation="sdpa", dtype=dtype,
    )
    return model.requires_grad_(False).to(device).eval()

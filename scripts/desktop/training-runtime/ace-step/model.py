"""The pinned trainable model."""

from pathlib import Path

from common.base import load_release

RELEASE = load_release(Path(__file__).parent)
FAMILY = RELEASE["family"]


def load_model(folder, device, dtype):
    """Load the frozen model with the trainer's own class instead of code from the weights folder."""
    from acestep.models.sft.modeling_acestep_v15_base import AceStepConditionGenerationModel

    model = AceStepConditionGenerationModel.from_pretrained(
        folder / FAMILY, use_safetensors=True, local_files_only=True, attn_implementation="sdpa", dtype=dtype,
    )
    return model.requires_grad_(False).to(device).eval()

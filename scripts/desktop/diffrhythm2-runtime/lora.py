"""Apply a verified PEFT adapter to one local DiffRhythm 2 DiT instance."""

import json


def merge_dit_lora(transformer, directory, strength):
    from safetensors.torch import load_file

    config = json.loads((directory / "adapter_config.json").read_text(encoding="utf-8"))
    alpha = config["lora_alpha"]
    if (config["peft_type"] != "LORA" or config.get("alpha_pattern") or config.get("use_dora")
            or config.get("use_rslora") or config.get("fan_in_fan_out") or not 1 <= alpha <= 4096):
        raise ValueError("Unsupported DiffRhythm 2 PEFT configuration")

    deltas = load_file(str(directory / "adapter_model.safetensors"))
    prefix = "base_model.model."
    update = []
    for key, down in deltas.items():
        name, _, suffix = key.rpartition(".lora_A.")
        if not name.startswith(prefix) or suffix not in ("weight", "default.weight"):
            continue
        module = name.removeprefix(prefix)
        up = deltas.get(f"{name}.lora_B.{suffix}")
        try:
            weight = transformer.get_parameter(f"{module}.weight")
        except AttributeError as error:
            raise ValueError(f"LoRA projection is not part of this DiT: {module}") from error
        if (down.ndim != 2 or up is None or up.ndim != 2 or down.shape[0] != up.shape[1]
                or not 1 <= down.shape[0] <= 1024 or weight.shape != (up.shape[0], down.shape[1])):
            raise ValueError(f"LoRA matrices do not match the selected DiT: {module}")
        update.append((weight, up, down))
    if not update or len(update) * 2 != len(deltas):
        raise ValueError("Incomplete DiffRhythm 2 LoRA matrix pairs")

    for weight, up, down in update:
        weight.addmm_(up.to(weight), down.to(weight), alpha=strength * alpha / down.shape[0])

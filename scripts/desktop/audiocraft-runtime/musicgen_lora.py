"""Map Transformers MusicGen Small PEFT tensors to the pinned AudioCraft LM."""

import json


def target_weight(language_model, module):
    if module == "enc_to_dec_proj":
        return language_model.condition_provider.conditioners["description"].output_proj.weight
    if module.startswith("decoder.lm_heads."):
        return language_model.linears[int(module.rsplit(".", 1)[1])].weight
    prefix = "decoder.model.decoder."
    if module.startswith(prefix + "embed_tokens."):
        return language_model.emb[int(module.rsplit(".", 1)[1])].weight
    if not module.startswith(prefix + "layers."):
        raise ValueError(f"Unsupported MusicGen LoRA target: {module}")

    layer_index, projection = module.removeprefix(prefix + "layers.").split(".", 1)
    layer = language_model.transformer.layers[int(layer_index)]
    if projection == "fc1":
        return layer.linear1.weight
    if projection == "fc2":
        return layer.linear2.weight
    attention, projection = projection.split(".", 1)
    if attention not in ("self_attn", "encoder_attn"):
        raise ValueError(f"Unsupported MusicGen LoRA target: {module}")
    destination = layer.self_attn if attention == "self_attn" else layer.cross_attention
    if projection == "out_proj":
        return destination.out_proj.weight
    if projection not in ("q_proj", "k_proj", "v_proj"):
        raise ValueError(f"Unsupported MusicGen LoRA target: {module}")
    index = ("q_proj", "k_proj", "v_proj").index(projection)
    return destination.in_proj_weight.chunk(3, dim=0)[index]


def merge(language_model, directory, strength):
    from safetensors.torch import load_file

    config = json.loads((directory / "adapter_config.json").read_text(encoding="utf-8"))
    alpha = config["lora_alpha"]
    if (config["peft_type"] != "LORA" or config["base_model_name_or_path"] != "facebook/musicgen-small"
            or config.get("alpha_pattern") or config.get("use_dora") or config.get("use_rslora")
            or config.get("fan_in_fan_out") or not 1 <= alpha <= 4096):
        raise ValueError("Unsupported MusicGen Small PEFT configuration")
    tensors = load_file(str(directory / "adapter_model.safetensors"))
    prefix = "base_model.model."
    updates = []
    for key, down in tensors.items():
        if not key.startswith(prefix):
            raise ValueError("Unsupported MusicGen Small PEFT tensor name")
        if key.endswith(".lora_embedding_A"):
            name = key.removesuffix(".lora_embedding_A")
            up = tensors.get(f"{name}.lora_embedding_B")
            destination = target_weight(language_model, name.removeprefix(prefix)).T
        else:
            name, _, suffix = key.rpartition(".lora_A.")
            if not name or suffix not in ("weight", "default.weight"):
                continue
            up = tensors.get(f"{name}.lora_B.{suffix}")
            destination = target_weight(language_model, name.removeprefix(prefix))
        if (down.ndim != 2 or up is None or up.ndim != 2 or down.shape[0] != up.shape[1]
                or not 1 <= down.shape[0] <= 1024 or destination.shape != (up.shape[0], down.shape[1])):
            raise ValueError(f"Incompatible MusicGen Small LoRA dimensions: {name}")
        updates.append((destination, up, down))
    if not updates or len(updates) * 2 != len(tensors):
        raise ValueError("Incomplete MusicGen Small LoRA matrix pairs")
    for destination, up, down in updates:
        if not up.isfinite().all() or not down.isfinite().all():
            raise ValueError("MusicGen Small LoRA weights must be finite")
        destination.addmm_(up.to(destination), down.to(destination), alpha=strength * alpha / down.shape[0])

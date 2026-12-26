"""Write the reference `src/train/proof.rs` compares the gradients with.

    python reference.py <model.gguf> <cache> <adapter> <folder>

Needs the environment of the Python trainer and the package `gguf`. `cache` holds recordings that
trainer or `ace-step-mlx` prepared for the same model, `adapter` is a LoRA trained on it. The weights
come from the file of the app, the computation from the published model code. PyTorch computes
everything in FP32 on the CPU, which takes about 11 GB of memory for SFT and 25 GB for XL-SFT.
"""

import json
import sys
from pathlib import Path

import torch
from gguf import GGMLQuantizationType, GGUFReader
from peft import PeftModel
from safetensors.torch import load_file, save_file
from transformers.modeling_utils import no_init_weights

TIMES = (0.3, 0.7, 0.5)


def numbers(tensor) -> torch.Tensor:
    """A tensor of the model file in FP32."""
    values = torch.from_numpy(tensor.data.copy())
    if tensor.tensor_type == GGMLQuantizationType.BF16:
        values = values.view(torch.bfloat16)
    return values.reshape(tensor.shape.tolist()[::-1]).float()


def load(reader: GGUFReader, prefix: str, part: str, sizes: str = "") -> torch.nn.Module:
    """The class `part` of the published code with the weights below `prefix`. Where the configuration
    has a size with `sizes` before its name, that one counts."""
    fields = json.loads(reader.fields["acestep.config_json"].contents())
    if "encoder_hidden_size" in fields:
        from acestep.models.xl_sft import modeling_acestep_v15_xl_base as published
    else:
        from acestep.models.sft import modeling_acestep_v15_base as published
    if sizes:
        fields |= {name.removeprefix(sizes): size for name, size in fields.items() if name.startswith(sizes)}
    config = published.AceStepConfig(**fields)
    config._attn_implementation = "sdpa"
    with no_init_weights():
        model = getattr(published, part)(config).float()
    tensors = (tensor for tensor in reader.tensors if tensor.name.startswith(prefix))
    model.load_state_dict({tensor.name.removeprefix(prefix): numbers(tensor) for tensor in tensors}, assign=True)
    return model.requires_grad_(False)


def read_timbre(reader: GGUFReader, silence: torch.Tensor) -> torch.Tensor:
    """What stands for the voice to imitate where a song has none."""
    encoder = load(reader, "encoder.timbre_encoder.", "AceStepTimbreEncoder", "encoder_")
    return encoder(silence[None, :1], torch.zeros(1, dtype=torch.long))[0]


def draw(song: dict, silence: torch.Tensor, number: int) -> dict:
    """Mix a recording with noise that depends only on the number of the draw."""
    latents = song["target_latents"].float()
    noise = torch.randn(latents.shape, generator=torch.Generator().manual_seed(100 + number))
    time = torch.tensor([TIMES[number]])
    return {
        "xt": time * noise + (1 - time) * latents,
        "t": time,
        "flow": noise - latents,
        "encoder": song["encoder_hidden_states"].float(),
        "context": torch.cat([silence[None, : latents.shape[1]], torch.ones_like(latents)], dim=-1),
    }


def learn(decoder: PeftModel, inputs: dict) -> dict:
    """The output, the loss and its gradient by every matrix of the adapter."""
    output = decoder(
        hidden_states=inputs["xt"],
        timestep=inputs["t"],
        timestep_r=inputs["t"],
        attention_mask=torch.ones(inputs["xt"].shape[:2]),
        encoder_hidden_states=inputs["encoder"],
        encoder_attention_mask=torch.ones(inputs["encoder"].shape[:2]),
        context_latents=inputs["context"],
    )[0]
    loss = torch.nn.functional.mse_loss(output, inputs["flow"])
    decoder.zero_grad()
    loss.backward()
    gradients = {
        "grad." + name.replace(".default", ""): parameter.grad.contiguous()
        for name, parameter in decoder.named_parameters()
        if parameter.grad is not None
    }
    return {"output": output.detach().contiguous(), "loss": loss.detach()[None], **gradients}


def main(model: str, cache: str, adapter: str, folder: str) -> None:
    reader = GGUFReader(model)
    silence = next(numbers(tensor) for tensor in reader.tensors if tensor.name == "silence_latent")
    decoder = PeftModel.from_pretrained(load(reader, "decoder.", "AceStepDiTModel"), adapter, is_trainable=True).eval()
    timbre = read_timbre(reader, silence).contiguous()
    Path(folder).mkdir(parents=True, exist_ok=True)
    songs = sorted(Path(cache).glob("*.safetensors"))
    for number, file in enumerate(songs[: len(TIMES)]):
        inputs = draw(load_file(file), silence, number)
        save_file({"timbre": timbre, **inputs, **learn(decoder, inputs)}, f"{folder}/{number}.safetensors")


if __name__ == "__main__":
    main(*sys.argv[1:])

"""Write the reference `src/train/proof.rs` compares the gradients with.

    python reference.py <base> <cache> <adapter> <folder>

Needs the environment of the Python trainer. `cache` holds recordings it prepared, `adapter` is a
trained LoRA. PyTorch computes everything in FP32 on the CPU, which takes about 11 GB of memory.
"""

import sys
from pathlib import Path

RUNTIME = Path(__file__).parents[2] / "scripts/desktop/training-runtime"
sys.path[:0] = [str(RUNTIME / "ace-step"), str(RUNTIME)]

import torch
from model import load_model
from peft import PeftModel
from safetensors.torch import load_file, save_file

TIMES = (0.3, 0.7, 0.5)


def draw(song: dict, number: int) -> dict:
    """Mix a recording with noise that depends only on the number of the draw."""
    latents = song["target_latents"].float()
    noise = torch.randn(latents.shape, generator=torch.Generator().manual_seed(100 + number))
    time = torch.tensor([TIMES[number]])
    return {
        "xt": time * noise + (1 - time) * latents,
        "t": time,
        "flow": noise - latents,
        "encoder": song["encoder_hidden_states"].float(),
        "context": song["context_latents"].float(),
    }


def learn(decoder: PeftModel, song: dict, inputs: dict) -> dict:
    """The output, the loss and its gradient by every matrix of the adapter."""
    output = decoder(
        hidden_states=inputs["xt"],
        timestep=inputs["t"],
        timestep_r=inputs["t"],
        attention_mask=song["attention_mask"].float(),
        encoder_hidden_states=inputs["encoder"],
        encoder_attention_mask=song["encoder_attention_mask"].float(),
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


def main(base: str, cache: str, adapter: str, folder: str) -> None:
    model = load_model(Path(base), torch.device("cpu"), torch.float32)
    decoder = PeftModel.from_pretrained(model.decoder, adapter, is_trainable=True).eval()
    Path(folder).mkdir(parents=True, exist_ok=True)
    songs = sorted(Path(cache).glob("*.safetensors"))
    for number, file in enumerate(songs[: len(TIMES)]):
        song = load_file(file)
        inputs = draw(song, number)
        save_file({**inputs, **learn(decoder, song, inputs)}, f"{folder}/{number}.safetensors")


if __name__ == "__main__":
    main(*sys.argv[1:])

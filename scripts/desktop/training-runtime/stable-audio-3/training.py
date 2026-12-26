"""Run the official MLX LoRA trainer on cached latents."""

import contextlib
import sys
from unittest import mock

import adapter
import upstream
from common import stop
from common.checkpoints import WEIGHTS
from common.events import progress
from progress import ProgressStream

# The longest excerpt upstream trains the small models on, about 120 seconds.
MAX_CROP = 1300


def arguments(request, frames, checkpoints):
    """Build the trainer's command line.

    The trainer restarts its random numbers on every launch. Adding the step to the seed keeps a
    continued run from repeating the noise it has already seen.
    """
    options, work, step = request.options, request.work, checkpoints.latest()
    values = {
        "--dit": "sm-music",
        "--latents-dir": work / "cache",
        "--save-dir": work / "runs",
        "--name": "lora",
        "--latent-crop-length": min(frames, MAX_CROP),
        "--prompt-config": work / "prompts.json",
        "--rank": options.rank,
        "--alpha": options.alpha,
        "--lr": options.learning_rate,
        "--batch-size": options.batch_size,
        "--max-steps": options.steps,
        "--checkpoint-every": options.checkpoint_every,
        "--seed": options.seed + step,
    }
    if step:
        values["--lora-ckpt-path"] = checkpoints.step(step) / WEIGHTS
    return [str(part) for pair in values.items() for part in pair]


def run(request, frames, checkpoints):
    """Continue at the last checkpoint. The trainer has no optimizer state, the adapter is all it needs."""
    completed, total = checkpoints.latest(), request.options.steps
    progress("train", completed, total)
    if completed == total:
        return
    trainer = upstream.module("lora_train_mlx")
    write_checkpoint = trainer.save_lora_checkpoint

    def save(bundle, _, *, extra_config, **config):
        with checkpoints.saving(extra_config["step"]) as folder:
            adapter.save(folder, lambda path: write_checkpoint(bundle, path, extra_config=extra_config, **config))

    argv = [trainer.__file__, *arguments(request, frames, checkpoints)]
    # Use the caption unchanged. By default the trainer shuffles and drops tags.
    (request.work / "prompts.json").write_text('{"tag_keys": ["prompt"], "hide_tag_names": true, "shuffle": false}')
    with (
        mock.patch.object(trainer, "save_lora_checkpoint", save),
        mock.patch.object(sys, "argv", argv),
        contextlib.chdir(request.work),
        contextlib.redirect_stdout(ProgressStream(completed, total)),
    ):
        trainer.main()
    stop.check()

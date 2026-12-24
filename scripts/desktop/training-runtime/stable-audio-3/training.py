"""Run the official MLX LoRA trainer on cached latents."""

import contextlib
import sys
from unittest import mock

import upstream
from progress import ProgressStream

# The longest excerpt upstream trains the small models on, about 120 seconds.
MAX_CROP = 1300


def arguments(options, dataset, work, frames, resume):
    """Build the trainer's command line.

    The trainer restarts its random numbers on every launch. Adding the step to the seed keeps a
    continued run from repeating the noise it has already seen.
    """
    step, checkpoint = resume or (0, None)
    values = {
        "--dit": "sm-music",
        "--latents-dir": dataset,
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
    if checkpoint:
        values["--lora-ckpt-path"] = checkpoint
    return [str(part) for pair in values.items() for part in pair]


def run(options, dataset, work, frames, checkpoints):
    """Train up to options.steps. An interrupt ends the run after one more checkpoint."""
    trainer = upstream.module("lora_train_mlx")
    write_checkpoint = trainer.save_lora_checkpoint

    def save(bundle, _, *, extra_config, **config):
        checkpoints.save(
            extra_config["step"],
            lambda path: write_checkpoint(bundle, path, extra_config=extra_config, **config),
        )

    resume = checkpoints.latest()
    argv = [trainer.__file__, *arguments(options, dataset, work, frames, resume)]
    # Use the caption unchanged. By default the trainer shuffles and drops tags.
    (work / "prompts.json").write_text('{"tag_keys": ["prompt"], "hide_tag_names": true, "shuffle": false}')
    with (
        mock.patch.object(trainer, "save_lora_checkpoint", save),
        mock.patch.object(sys, "argv", argv),
        contextlib.chdir(work),
        contextlib.redirect_stdout(ProgressStream(resume[0] if resume else 0, options.steps)),
    ):
        trainer.main()

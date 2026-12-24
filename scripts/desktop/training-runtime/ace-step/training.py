"""Train the LoRA with Side-Step's corrected flow matching step.

Side-Step's own loop counts epochs, stops without saving, and its resume silently drops the
adapter weights: it loads PEFT's exported names with strict=False into differently named
parameters. This loop therefore only calls Side-Step's training step, optimizer and schedule.
"""

import math

import torch

import stop
from events import TrainingError, progress, report
from playlist import song


class Trainer:
    """Every step depends only on the seed, its number and the state, so a resumed run repeats it."""

    def __init__(self, model, options, device):
        from acestep.training_v2.configs import LoRAConfigV2, TrainingConfigV2
        from acestep.training_v2.fixed_lora_module import FixedLoRAModule
        from acestep.training_v2.optim import build_optimizer, build_scheduler
        from acestep.training_v2.trainer_helpers import configure_memory_features

        self.options = options
        self.completed = 0
        self.settings = TrainingConfigV2(
            learning_rate=options.learning_rate,
            timestep_mu=model.config.timestep_mu,
            timestep_sigma=model.config.timestep_sigma,
        )
        torch.manual_seed(options.seed)
        self.module = FixedLoRAModule(
            model, LoRAConfigV2(r=options.rank, alpha=options.alpha), self.settings, device, model.dtype,
        )
        self.decoder = self.module.model.decoder
        self.module.force_input_grads_for_checkpointing, *_ = configure_memory_features(self.decoder)
        self.weights = {name: weight for name, weight in self.decoder.named_parameters() if weight.requires_grad}
        self.optimizer = build_optimizer(
            self.weights.values(), lr=options.learning_rate, weight_decay=self.settings.weight_decay,
            device_type=device.type,
        )
        self.schedule = build_scheduler(
            self.optimizer, total_steps=options.steps, warmup_steps=self.settings.warmup_steps,
            lr=options.learning_rate,
        )

    def state(self):
        return {
            "step": self.completed,
            "weights": {name: weight.detach() for name, weight in self.weights.items()},
            "optimizer": self.optimizer.state_dict(),
            "schedule": self.schedule.state_dict(),
        }

    @torch.no_grad()
    def restore(self, state):
        if state["weights"].keys() != self.weights.keys():
            raise TrainingError("checkpoint_mismatch")
        for name, weight in self.weights.items():
            weight.copy_(state["weights"][name])
        self.optimizer.load_state_dict(state["optimizer"])
        self.schedule.load_state_dict(state["schedule"])
        self.completed = state["step"]

    def _songs(self, count):
        first = self.completed * self.options.batch_size
        return [song(first + index, count, self.options.seed) for index in range(self.options.batch_size)]

    def step(self, load, count):
        """Average the gradients of single songs. A padded batch would add silence the model hears."""
        torch.manual_seed(self.options.seed + self.completed)
        total = 0.0
        for index in self._songs(count):
            loss = self.module.training_step(load(index)) / self.options.batch_size
            loss.backward()
            total += loss.item()
        if not math.isfinite(total):
            raise TrainingError("training_diverged")
        torch.nn.utils.clip_grad_norm_(self.weights.values(), self.settings.max_grad_norm)
        self.optimizer.step()
        self.schedule.step()
        self.optimizer.zero_grad(set_to_none=True)
        self.completed += 1
        return total


def _save(trainer, checkpoint):
    checkpoint.save(trainer.state())
    report("checkpoint", step=trainer.completed)


def run(trainer, checkpoint, load, count):
    """Train until the last step, saving regularly and before honoring a stop request."""
    options = trainer.options
    trainer.decoder.train()
    progress("train", trainer.completed, options.steps)
    while trainer.completed < options.steps:
        loss = trainer.step(load, count)
        progress("train", trainer.completed, options.steps, loss=loss)
        if stop.requested() or trainer.completed % options.checkpoint_every == 0 or trainer.completed == options.steps:
            _save(trainer, checkpoint)
        stop.check()

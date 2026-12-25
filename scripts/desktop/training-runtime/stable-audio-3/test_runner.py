"""Run whole jobs against a stand-in for the official trainer."""

import argparse
import json
import signal
import struct
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

import latent_cache
import runner
import upstream
from common import base, memory
from common.testing import OPTIONS, FolderTest


def write_adapter(_, path, *, extra_config, **config):
    header = json.dumps({"__metadata__": {"lora_config": json.dumps({**config, **extra_config})}}).encode()
    Path(path).write_bytes(struct.pack("<Q", len(header)) + header)


class FakeTrainer:
    """Counts steps like lora_train_mlx.main and saves through its replaceable function."""

    __file__ = "lora_train_mlx.py"
    save_lora_checkpoint = staticmethod(write_adapter)

    def __init__(self, terminate_at=None):
        self.terminate_at = terminate_at
        self.first_step = None
        self.seed = None

    def main(self):
        parser = argparse.ArgumentParser()
        for name in ("--max-steps", "--checkpoint-every", "--seed"):
            parser.add_argument(name, type=int)
        parser.add_argument("--lora-ckpt-path")
        args, _ = parser.parse_known_args(sys.argv[1:])
        step = saved = int(Path(args.lora_ckpt_path).parent.name.removeprefix("step-")) if args.lora_ckpt_path else 0
        self.first_step, self.seed = step + 1, args.seed
        if self.terminate_at == 0:
            signal.raise_signal(signal.SIGTERM)
        try:
            print(f"\rStep {step}, Epoch 0:", end="")
            while step < args.max_steps:
                step += 1
                if step == self.terminate_at:
                    signal.raise_signal(signal.SIGTERM)
                print(f"\rStep {step}, Epoch 0: [train/loss=1.5]", end="")
                if step % args.checkpoint_every == 0:
                    self.save(step)
                    saved = step
        except KeyboardInterrupt:
            pass
        if step != saved:
            self.save(step)

    def save(self, step):
        self.save_lora_checkpoint(None, "ignored", rank=16, extra_config={"step": step})


class RunnerTest(FolderTest):
    def run_job(self, trainer=None, encode=lambda _: (b"latents", {"latent_shape": [256, 64]}), **fields):
        core = SimpleNamespace(clear_cache=lambda: None)
        with (
            mock.patch.dict(sys.modules, {
                "mlx": SimpleNamespace(core=core), "mlx.core": core,
                "numpy": SimpleNamespace(save=lambda path, latents: Path(path).write_bytes(latents)),
            }),
            mock.patch.object(base, "verify"),
            mock.patch.object(upstream, "connect"),
            mock.patch.object(upstream, "module", lambda name: SimpleNamespace() if name == "weights" else trainer),
            mock.patch.object(latent_cache, "Encoder", lambda _: encode),
            mock.patch.object(memory, "peak_footprint", lambda: 1024),
        ):
            return self.run_command(["train", str(self.write_request(**fields))], runner.train)

    def test_reports_all_phases_and_publishes_the_last_checkpoint(self):
        status, reported = self.run_job(FakeTrainer())
        self.assertEqual(status, 0)
        phases = [event.get("phase", event["type"]) for event in reported]
        self.assertEqual(list(dict.fromkeys(phases)), ["prepare", "cache", "train", "checkpoint", "result"])
        for phase in ("prepare", "cache", "train"):
            self.assertEqual(reported[phases.index(phase)]["completed"], 0)
        result = reported[-1]
        self.assertEqual(json.loads(Path(result["config"]).read_text())["step"], 10)
        self.assertTrue(Path(result["weights"]).is_file())
        self.assertEqual(result["peak_memory_bytes"], 1024)
        self.assertEqual(set(result["seconds"]), {"prepare", "cache", "train"})
        checkpoints = [Path(event["folder"]) for event in reported if event["type"] == "checkpoint"]
        self.assertEqual([json.loads((path / "adapter_config.json").read_text())["step"] for path in checkpoints], [5, 10])

    def test_continues_a_stopped_job_at_its_checkpoint(self):
        status, reported = self.run_job(FakeTrainer(terminate_at=7))
        self.assertEqual((status, reported[-1]["type"], reported[-1]["step"]), (143, "checkpoint", 7))
        self.assertFalse((self.folder / "output").exists())

        resumed = FakeTrainer()
        status, reported = self.run_job(resumed)
        self.assertEqual((status, reported[-1]["type"]), (0, "result"))
        self.assertIn({"type": "progress", "phase": "train", "completed": 7, "total": 10}, reported)
        self.assertEqual((resumed.first_step, resumed.seed), (8, OPTIONS["seed"] + 7))

    def test_a_stop_before_the_first_step_saves_nothing(self):
        def terminate(_):
            signal.raise_signal(signal.SIGTERM)

        for job in ({"trainer": FakeTrainer(terminate_at=0)}, {"encode": terminate}):
            with self.subTest(job=job):
                status, reported = self.run_job(**job, trigger=next(iter(job)))
                self.assertEqual((status, reported[-1]["type"]), (143, "progress"))

    def test_a_finished_run_only_publishes_again(self):
        self.run_job(FakeTrainer())
        status, reported = self.run_job(trainer=None)
        self.assertEqual((status, reported[-1]["type"]), (0, "result"))

    def test_refuses_to_continue_with_other_options(self):
        self.run_job(FakeTrainer(terminate_at=7))
        _, reported = self.run_job(FakeTrainer(), options={**OPTIONS, "learning_rate": 1e-3})
        self.assertEqual(reported[-1], {"type": "error", "code": "checkpoint_mismatch"})


if __name__ == "__main__":
    unittest.main()

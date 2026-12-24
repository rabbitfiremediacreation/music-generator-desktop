"""Run whole jobs against a stand-in for the official trainer."""

import argparse
import contextlib
import io
import json
import signal
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

import events
import latent_cache
import runner
import upstream
from test_request import OPTIONS, request_data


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
        step = saved = int(Path(args.lora_ckpt_path).stem.removeprefix("step-")) if args.lora_ckpt_path else 0
        self.first_step, self.seed = step + 1, args.seed
        try:
            while step < args.max_steps:
                step += 1
                print(f"\rStep {step}, Epoch 0: [train/loss=1.5]", end="")
                if step % args.checkpoint_every == 0:
                    self.save(step)
                    saved = step
                if step == self.terminate_at:
                    signal.raise_signal(signal.SIGTERM)
        except KeyboardInterrupt:
            pass
        if step != saved:
            self.save(step)

    def save(self, step):
        self.save_lora_checkpoint(None, "ignored", rank=16, extra_config={"step": step})


class RunnerTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.base = self.root / "base"
        self.base.mkdir()
        for name in upstream.WEIGHTS:
            (self.base / name).write_text(name)
        (self.root / "a.wav").write_bytes(b"audio")
        self.addCleanup(signal.signal, signal.SIGTERM, signal.getsignal(signal.SIGTERM))

    def run_job(self, trainer=None, **changes):
        data = request_data(
            base=str(self.base), work=str(self.root / "work"), output=str(self.root / "output"),
            items=[{"audio": str(self.root / "a.wav"), "caption": "warm piano"}],
        )
        path = self.root / "request.json"
        path.write_text(json.dumps({**data, **changes}), encoding="utf-8")
        mlx = SimpleNamespace(get_peak_memory=lambda: 1024, clear_cache=lambda: None)
        metadata = {"latent_shape": [256, 64]}
        output = io.StringIO()
        with (
            mock.patch.dict(sys.modules, {
                "mlx": SimpleNamespace(core=mlx), "mlx.core": mlx,
                "numpy": SimpleNamespace(save=lambda path, latents: Path(path).write_bytes(latents)),
            }),
            mock.patch.object(upstream, "module", lambda name: trainer if name != "weights" else SimpleNamespace()),
            mock.patch.object(latent_cache.Encoder, "__call__", lambda *_: (b"latents", metadata)),
            mock.patch.object(sys, "path", list(sys.path)),
            mock.patch.object(sys, "__stdout__", output),
            contextlib.redirect_stderr(io.StringIO()),
        ):
            status = runner.main(["train", str(path)])
        return status, [json.loads(line) for line in output.getvalue().splitlines()]

    def test_reports_all_phases_and_exports_the_last_checkpoint(self):
        status, reported = self.run_job(FakeTrainer())
        self.assertEqual(status, 0)
        phases = [event.get("phase", event["type"]) for event in reported]
        self.assertEqual(list(dict.fromkeys(phases)), ["prepare", "cache", "train", "checkpoint", "result"])
        result = reported[-1]
        self.assertEqual(json.loads(Path(result["config"]).read_text())["step"], 10)
        self.assertTrue(Path(result["weights"]).is_file())
        self.assertEqual(result["peak_memory_bytes"], 1024)
        self.assertEqual(set(result["seconds"]), {"prepare", "cache", "train"})

    def test_continues_a_terminated_job_at_its_checkpoint(self):
        status, reported = self.run_job(FakeTrainer(terminate_at=7))
        self.assertEqual(status, 1)
        self.assertEqual(reported[-2:], [{"type": "checkpoint", "step": 7}, {"type": "error", "code": "cancelled"}])
        self.assertFalse((self.root / "output").exists())

        resumed = FakeTrainer()
        status, reported = self.run_job(resumed)
        self.assertEqual((status, reported[-1]["type"]), (0, "result"))
        self.assertEqual(resumed.first_step, 8)
        self.assertEqual(resumed.seed, OPTIONS["seed"] + 7)

    def test_refuses_to_continue_with_other_options(self):
        self.run_job(FakeTrainer(terminate_at=7))
        _, reported = self.run_job(FakeTrainer(), options={**OPTIONS, "learning_rate": 1e-3})
        self.assertEqual(reported[-1], {"type": "error", "code": "checkpoint_mismatch"})

    def test_names_missing_weights_and_hides_unexpected_failures(self):
        trainer = FakeTrainer()
        trainer.main = mock.Mock(side_effect=RuntimeError("private path"))
        self.assertEqual(self.run_job(trainer)[1][-1], {"type": "error", "code": "training_failed"})
        (self.base / upstream.WEIGHTS[0]).unlink()
        self.assertEqual(self.run_job(trainer)[1][-1], {"type": "error", "code": "base_missing"})


class EventTest(unittest.TestCase):
    def test_writes_one_json_line_to_the_original_stdout(self):
        output = io.StringIO()
        with mock.patch.object(sys, "__stdout__", output), contextlib.redirect_stdout(io.StringIO()) as redirected:
            events.report("checkpoint", step=5)
        self.assertEqual(output.getvalue(), '{"type": "checkpoint", "step": 5}\n')
        self.assertEqual(redirected.getvalue(), "")


if __name__ == "__main__":
    unittest.main()

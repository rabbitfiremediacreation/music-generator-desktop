import contextlib
import io
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import wave

import audiocraft_synth as synth


def generation_args(
    profile,
    models_dir,
    duration,
    prompt="Cello, pizzicato, à 94 BPM",
    seed=123,
    **sampling,
):
    args = [
        "--profile", profile,
        "--models-dir", str(models_dir),
        f"--prompt={prompt}",
        "--duration", str(duration),
        "--seed", str(seed),
        "--output", str(models_dir / "output.wav"),
    ]
    flags = {
        "use_sampling": "--use-sampling",
        "top_k": "--top-k",
        "top_p": "--top-p",
        "temperature": "--temperature",
        "cfg_coef": "--cfg-coef",
        "two_step_cfg": "--two-step-cfg",
    }
    for name, value in sampling.items():
        args.extend([flags[name], str(value).lower() if isinstance(value, bool) else str(value)])
    return args


class RunnerTest(unittest.TestCase):
    def test_accepts_musicgen_duration_range_and_magnet_fixed_duration(self):
        cases = (
            ("musicgen-small", 1),
            ("musicgen-small", 2.5),
            ("musicgen-small", 30),
            ("magnet-small-30secs", 30),
        )
        for profile, duration in cases:
            with self.subTest(profile=profile, duration=duration):
                args = synth.parse_args(generation_args(profile, Path("models"), duration, seed=0xFFFFFFFF))
                self.assertEqual(args.duration, duration)
                self.assertEqual(args.seed, 0xFFFFFFFF)
                self.assertEqual(args.prompt, "Cello, pizzicato, à 94 BPM")

    def test_rejects_unsupported_profiles_durations_and_inputs(self):
        cases = (
            ("musicgen-small", 0, "Piano", 123),
            ("musicgen-small", 31, "Piano", 123),
            ("musicgen-small", float("nan"), "Piano", 123),
            ("musicgen-small", float("inf"), "Piano", 123),
            ("magnet-small-30secs", 29, "Piano", 123),
            ("magnet-small-30secs", 29.99, "Piano", 123),
            ("magnet-small-30secs", 31, "Piano", 123),
            ("musicgen-melody", 5, "Piano", 123),
            ("musicgen-small", 5, "\t ", 123),
            ("musicgen-small", 5, "Piano", -1),
            ("musicgen-small", 5, "Piano", 0x100000000),
        )
        for profile, duration, prompt, seed in cases:
            with self.subTest(profile=profile, duration=duration, prompt=prompt, seed=seed):
                with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as err:
                    synth.parse_args(generation_args(profile, Path("models"), duration, prompt, seed))
                self.assertEqual(err.exception.code, 2)

    def test_uses_distinct_local_checkpoints_and_shared_t5_files(self):
        with tempfile.TemporaryDirectory() as temp:
            models_dir = Path(temp)
            root = models_dir.resolve() / "audiocraft"
            for profile in synth.PROFILES:
                folder = root / profile
                folder.mkdir(parents=True)
                for name in synth.CHECKPOINT_FILES:
                    (folder / name).touch()

            encoder = root / "t5-base"
            encoder.mkdir()
            for name in synth.T5_FILES:
                (encoder / name).touch()
            for profile in synth.PROFILES:
                with self.subTest(profile=profile):
                    self.assertEqual(synth.model_paths(models_dir, profile), (root / profile, encoder))

            (encoder / "spiece.model").unlink()
            with self.assertRaisesRegex(FileNotFoundError, "spiece.model"):
                synth.model_paths(models_dir, "magnet-small-30secs")

    def test_missing_checkpoint_exits_before_loading_runtime(self):
        with tempfile.TemporaryDirectory() as temp, patch.object(synth, "load_runtime") as runtime:
            with patch.dict(os.environ), self.assertRaisesRegex(FileNotFoundError, "state_dict.bin"):
                synth.main(generation_args("musicgen-small", Path(temp), 3))
            runtime.assert_not_called()

    def test_disables_hub_and_pytorch_fallbacks_before_loading_runtime(self):
        with patch.dict(os.environ, {"HF_HUB_OFFLINE": "0", "TRANSFORMERS_OFFLINE": "0"}):
            synth.configure_offline()
            for setting in ("HF_HUB_OFFLINE", "TRANSFORMERS_OFFLINE", "HF_HUB_DISABLE_TELEMETRY", "TORCH_FORCE_WEIGHTS_ONLY_LOAD"):
                self.assertEqual(os.environ[setting], "1")

    def test_musicgen_sampling_defaults_match_audiocraft_1_3_0(self):
        args = synth.parse_args(generation_args("musicgen-small", Path("models"), 8))
        self.assertEqual(synth.musicgen_generation_params(args), {
            "duration": 8,
            "use_sampling": True,
            "top_k": 250,
            "top_p": 0.0,
            "temperature": 1.0,
            "cfg_coef": 3.0,
            "two_step_cfg": False,
        })

    def test_musicgen_accepts_non_default_sampling_and_magnet_rejects_it(self):
        args = synth.parse_args(generation_args(
            "musicgen-small",
            Path("models"),
            5,
            use_sampling=True,
            top_k=50,
            top_p=0.9,
            temperature=0.8,
            cfg_coef=4.5,
            two_step_cfg=True,
        ))
        self.assertEqual(synth.musicgen_generation_params(args), {
            "duration": 5,
            "use_sampling": True,
            "top_k": 50,
            "top_p": 0.9,
            "temperature": 0.8,
            "cfg_coef": 4.5,
            "two_step_cfg": True,
        })
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as err:
            synth.parse_args(generation_args("magnet-small-30secs", Path("models"), 30, cfg_coef=4.5))
        self.assertEqual(err.exception.code, 2)

    def test_rejects_invalid_musicgen_sampling(self):
        cases = (
            {"temperature": -0.1},
            {"temperature": float("nan")},
            {"temperature": float("inf")},
            {"top_p": -0.01},
            {"top_p": 1.01},
            {"top_k": -1},
            {"cfg_coef": -0.01},
            {"cfg_coef": 10.01},
            {"use_sampling": "maybe"},
        )
        for sampling in cases:
            with self.subTest(sampling=sampling):
                with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as err:
                    synth.parse_args(generation_args("musicgen-small", Path("models"), 5, **sampling))
                self.assertEqual(err.exception.code, 2)

    def test_passes_one_complete_description_to_each_model(self):
        recorded = {}

        class GenerationStarted(Exception):
            pass

        class Model:
            sample_rate = 32_000
            audio_channels = 1
            frame_rate = 50
            max_duration = 30

            def set_generation_params(self, **kwargs):
                recorded.update(kwargs)

            def generate(self, prompts):
                recorded["prompts"] = prompts
                raise GenerationStarted

        class ModelType:
            @staticmethod
            def get_pretrained(path, device="cpu"):
                self.assertEqual((path, device), ("/checkpoints", "cpu"))
                return Model()

        class Torch:
            def set_num_threads(self, _threads):
                return None

            def manual_seed(self, seed):
                recorded["seed"] = seed

        descriptions = (
            "A slowly building instrumental.",
            "Funky house, disco strings.",
            "A slowly building instrumental. Funky house, disco strings.",
        )
        for profile, duration, sampling in (("musicgen-small", 5, {"cfg_coef": 4.5}), ("magnet-small-30secs", 30, {})):
            for description in descriptions:
                with self.subTest(profile=profile, description=description):
                    recorded.clear()
                    args = synth.parse_args(generation_args(profile, Path("models"), duration, description, **sampling))
                    with patch.object(synth, "load_runtime", return_value=(Torch(), ModelType, ModelType)), self.assertRaises(GenerationStarted):
                        synth.generate(args, Path("/checkpoints"), Path("/t5"))
                    self.assertEqual(recorded["prompts"], [description])
                    if profile == "musicgen-small":
                        self.assertEqual(recorded["duration"], 5)
                        self.assertEqual(recorded["cfg_coef"], 4.5)
                        self.assertEqual(recorded["temperature"], 1.0)
                    self.assertEqual(recorded["seed"], 123)

    def test_accepts_adapter_argv_for_a_non_default_musicgen_request(self):
        args = synth.parse_args([
            "--profile", "musicgen-small",
            "--models-dir", "/models",
            "--prompt=brushed drums",
            "--duration", "5",
            "--seed", "42",
            "--use-sampling", "true",
            "--top-k", "50",
            "--top-p", "0.9",
            "--temperature", "0.8",
            "--cfg-coef", "4.5",
            "--two-step-cfg", "true",
            "--output", "/tmp/output.wav",
        ])
        self.assertEqual(synth.musicgen_generation_params(args)["cfg_coef"], 4.5)
        self.assertEqual(args.seed, 42)

    def test_writes_mono_32khz_pcm_wav(self):
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / "sample.wav"
            frames = b"\xff\x7f\x00\x80"
            synth.write_wav(output, frames)
            with wave.open(str(output), "rb") as wav:
                self.assertEqual(wav.getnchannels(), 1)
                self.assertEqual(wav.getsampwidth(), 2)
                self.assertEqual(wav.getframerate(), 32_000)
                self.assertEqual(wav.getnframes(), 2)
                self.assertEqual(wav.readframes(2), frames)


if __name__ == "__main__":
    unittest.main()

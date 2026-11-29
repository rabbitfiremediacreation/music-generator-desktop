import contextlib
import io
import json
import os
import struct
import sys
import tempfile
import unittest
import wave
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

import runner


class DiffRhythmRunnerTest(unittest.TestCase):
    def generation_args(self):
        return [
            "--models", "music/models", "--output", "song.wav",
            "--lyrics=--Hello\n城市晚安", "--style=--quiet piano", "--duration", "15.25", "--seed", "7",
        ]

    def test_accepts_multilingual_lyrics_and_fractional_duration(self):
        args = runner.parse_arguments(self.generation_args())
        self.assertEqual(args.lyrics, "--Hello\n城市晚安")
        self.assertEqual(args.style, "--quiet piano")
        self.assertEqual(args.duration, 15.25)
        self.assertEqual(args.seed, 7)
        self.assertEqual(args.steps, runner.DEFAULT_STEPS)
        self.assertEqual(args.cfg_strength, runner.DEFAULT_CFG_STRENGTH)

    def test_omitted_steps_and_cfg_keep_the_pinned_inference_defaults(self):
        args = runner.parse_arguments(self.generation_args())
        self.assertEqual((args.steps, args.cfg_strength), (16, 2.0))

    def test_accepts_non_default_steps_and_cfg_strength(self):
        args = self.generation_args()
        args.extend(["--steps", "32", "--cfg-strength", "3.5"])
        parsed = runner.parse_arguments(args)
        self.assertEqual(parsed.steps, 32)
        self.assertEqual(parsed.cfg_strength, 3.5)

    def test_accepts_zero_cfg_strength_to_disable_guidance(self):
        args = runner.parse_arguments(self.generation_args() + ["--cfg-strength", "0"])
        self.assertEqual(args.cfg_strength, 0.0)

    def test_rejects_non_finite_duration_and_out_of_range_seed(self):
        for flag, value in (("--duration", "nan"), ("--duration", "211"), ("--seed", "4294967296")):
            with self.subTest(flag=flag, value=value):
                args = self.generation_args()
                args[args.index(flag) + 1] = value
                with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as error:
                    runner.parse_arguments(args)
                self.assertEqual(error.exception.code, 2)

    def test_rejects_out_of_range_steps_and_cfg_strength(self):
        for extra in (["--steps", "0"], ["--steps", "201"], ["--cfg-strength", "nan"], ["--cfg-strength", "10.01"], ["--cfg-strength", "-0.1"]):
            with self.subTest(extra=extra):
                args = self.generation_args() + extra
                with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as error:
                    runner.parse_arguments(args)
                self.assertEqual(error.exception.code, 2)

    def test_non_default_steps_and_cfg_reach_sample_block_cache(self):
        args = runner.parse_arguments(self.generation_args() + ["--steps", "32", "--cfg-strength", "3.5"])
        torch = mock.Mock()
        model = mock.Mock()
        latents = runner.sample_latents(
            model, torch, "tokens", 76, "style-embedding", args.steps, args.cfg_strength, args.seed,
        )
        torch.manual_seed.assert_called_once_with(7)
        model.sample_block_cache.assert_called_once_with(
            text="tokens",
            duration=76,
            style_prompt="style-embedding",
            steps=32,
            cfg_strength=3.5,
            process_bar=False,
        )
        self.assertIs(latents, model.sample_block_cache.return_value)

    def test_default_cli_still_samples_with_sixteen_steps_and_cfg_two(self):
        args = runner.parse_arguments(self.generation_args())
        model = mock.Mock()
        runner.sample_latents(model, mock.Mock(), "t", 50, "s", args.steps, args.cfg_strength, args.seed)
        kwargs = model.sample_block_cache.call_args.kwargs
        self.assertEqual(kwargs["steps"], 16)
        self.assertEqual(kwargs["cfg_strength"], 2.0)

    def test_runtime_probe_sets_offline_flags_before_runtime_imports(self):
        def probe():
            self.assertEqual(os.environ["HF_HUB_OFFLINE"], "1")
            self.assertEqual(os.environ["TRANSFORMERS_OFFLINE"], "1")
            self.assertEqual(os.environ["HF_HUB_DISABLE_TELEMETRY"], "1")
            self.assertEqual(os.environ["TORCH_FORCE_WEIGHTS_ONLY_LOAD"], "1")

        with mock.patch.dict(os.environ), mock.patch.object(runner, "check_runtime", side_effect=probe):
            self.assertEqual(runner.main(["--check-runtime"]), 0)

    def test_requires_cuda_before_generation(self):
        torch = mock.Mock()
        torch.cuda.is_available.return_value = False
        with self.assertRaisesRegex(RuntimeError, "NVIDIA CUDA"):
            runner.require_cuda(torch)
        torch.zeros.assert_not_called()

    def test_runtime_probe_rejects_a_cpu_only_torch_package(self):
        torch = SimpleNamespace(version=SimpleNamespace(cuda=None))
        with mock.patch.dict(sys.modules, {"torch": torch}):
            with self.assertRaisesRegex(RuntimeError, "CUDA build of PyTorch"):
                runner.check_runtime()

    def test_maps_sections_and_phonemizes_english_and_mandarin(self):
        phonemize = mock.Mock(side_effect=[("h", [1, 2]), ("n", [3])])
        lyric = "[Verse]\nHello world\n\n[unknown]\n[chorus]\n你好世界\n!"
        self.assertEqual(
            runner.phonemize_lyrics(lyric, phonemize),
            [500, 511, 503, 511, 2, 3, 511, 504, 511, 4, 511],
        )
        self.assertEqual(phonemize.call_args_list, [mock.call("Hello world"), mock.call("你好世界")])

    def test_preserves_explicit_start_and_requires_spoken_content(self):
        phonemize = mock.Mock(return_value=("h", [7]))
        self.assertEqual(runner.phonemize_lyrics("[start]\nHi", phonemize), [500, 511, 8, 511])
        with self.assertRaisesRegex(ValueError, "Enter lyrics"):
            runner.phonemize_lyrics("[verse]\n!?", phonemize)

    def test_runner_checks_every_required_catalog_file(self):
        repository = Path(__file__).resolve().parents[3]
        profiles = runner.read_json(repository / "models/catalog.json")["profiles"]
        profile = next(profile for profile in profiles if profile["selection"]["provider"] == "diffrhythm2")
        catalog_files = {Path(name).relative_to("diffrhythm2").as_posix() for name in profile["files"]}
        self.assertEqual(catalog_files, set(runner.MODEL_FILES))

        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in catalog_files:
                file = root / name
                file.parent.mkdir(parents=True, exist_ok=True)
                file.touch()
            runner.verify_model_files(root)
            (root / "xlm-roberta/tokenizer.json").unlink()
            (root / "mulan/config.json").unlink()
            with self.assertRaisesRegex(FileNotFoundError, "mulan/config.json.*xlm-roberta/tokenizer.json"):
                runner.verify_model_files(root)

    def test_style_uses_local_encoder_and_treats_a_filename_as_text(self):
        with tempfile.TemporaryDirectory() as folder:
            models = Path(folder)
            configuration = {"audio_model": {"name": "OpenMuQ/MuQ-large-msd-iter"},
                             "text_model": {"name": "xlm-roberta-base"}}
            (models / "mulan").mkdir()
            config_file = models / "mulan/config.json"
            config_file.write_text(json.dumps(configuration), encoding="utf-8")
            misleading_file = models / "reference.wav"
            misleading_file.touch()

            torch = mock.Mock()
            muq = mock.Mock()
            mulan = muq.MuQMuLan.return_value
            tokenizer = mulan.mulan_module.text.tokenizer
            tokenizer.model_max_length = 512
            tokenizer.encode.return_value = [0, 1, 2]

            with mock.patch.dict(sys.modules, {"muq": muq}):
                runner.encode_style(torch, models, "cuda", str(misleading_file))

            muq.MuQMuLan.assert_called_once_with(config={
                "audio_model": {"name": str(models / "muq")},
                "text_model": {"name": str(models / "xlm-roberta")},
            })
            torch.load.assert_called_once_with(models / "mulan/pytorch_model.bin", map_location="cpu", weights_only=True)
            mulan.to.return_value.eval.return_value.assert_called_once_with(texts=[str(misleading_file)])
            self.assertEqual(runner.read_json(config_file), configuration)

    def test_rejects_empty_latents_and_decodes_a_short_eos_without_chunking(self):
        latents = mock.MagicMock()
        decoder = mock.Mock()
        channels_first = latents.__getitem__.return_value.transpose.return_value
        channels_first.shape = (1, 64, 0)
        with self.assertRaisesRegex(RuntimeError, "no audio frames"):
            runner.decode_latents(decoder, latents, 50)

        channels_first.shape = (1, 64, 19)
        self.assertIs(runner.decode_latents(decoder, latents, 50), decoder.decoder.return_value)
        decoder.decoder.assert_called_once_with(channels_first)
        decoder.decode_audio.assert_not_called()

        channels_first.shape = (1, 64, 51)
        self.assertIs(runner.decode_latents(decoder, latents, 51), decoder.decode_audio.return_value)
        decoder.decode_audio.assert_called_once_with(channels_first, overlap=5, chunk_size=20)
        self.assertEqual(latents.__getitem__.call_args.args[0], (slice(None), slice(None, 51), slice(None)))

    def test_writes_native_mono_pcm_and_removes_staging_files(self):
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder) / "song.wav"
            frames = struct.pack("<hhh", -32767, 0, 32767)
            runner.write_mono_wav(output, 48000, frames)
            with wave.open(str(output), "rb") as wav:
                self.assertEqual(wav.getparams()[:4], (1, 2, 48000, 3))
                self.assertEqual(wav.readframes(3), frames)
            with self.assertRaises(ValueError):
                runner.write_mono_wav(output, 48000, b"")
            self.assertEqual(list(Path(folder).iterdir()), [output])

    def test_instrumental_uses_only_the_upstream_section_tokens(self):
        arguments = [
            "--instrumental" if value.startswith("--lyrics=") else value
            for value in self.generation_args()
        ]
        args = runner.parse_arguments(arguments)
        self.assertTrue(args.instrumental)
        phonemize = mock.Mock(side_effect=AssertionError("An instrumental section must not need phonemes"))
        tokens = runner.phonemize_lyrics(args.lyrics, phonemize, instrumental=args.instrumental)
        self.assertEqual(tokens, [500, 511, 502, 511, 506, 511, 505, 511, 501, 511])
        phonemize.assert_not_called()
        with self.assertRaisesRegex(ValueError, "Enter lyrics"):
            runner.phonemize_lyrics(args.lyrics, phonemize)

    def test_instrumental_cannot_be_combined_with_lyrics_or_a_runtime_check(self):
        for arguments in [self.generation_args(), ["--check-runtime"]]:
            with self.subTest(arguments=arguments), contextlib.redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit):
                    runner.parse_arguments([*arguments, "--instrumental"])


if __name__ == "__main__":
    unittest.main()

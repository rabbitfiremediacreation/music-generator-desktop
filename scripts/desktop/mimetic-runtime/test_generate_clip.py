import contextlib
import io
import unittest
from types import SimpleNamespace

import generate_clip


class GenerateClipArgumentsTest(unittest.TestCase):
    def generation_args(self):
        return [
            "--model-folder", "models", "--output", "clip.wav",
            "--prompt", "house drums", "--bpm", "120", "--bars", "1",
            "--seed", "42", "--device", "cpu",
        ]

    def test_defaults_match_the_pinned_runtime(self):
        args = generate_clip.arguments(self.generation_args())
        self.assertEqual(args.steps, 50)
        self.assertEqual(args.cfg_scale, 6.0)

    def test_accepts_non_default_steps_and_cfg_scale(self):
        args = generate_clip.arguments(self.generation_args() + ["--steps", "32", "--cfg-scale", "4.5"])
        self.assertEqual(args.steps, 32)
        self.assertEqual(args.cfg_scale, 4.5)

    def test_rejects_out_of_range_steps_and_cfg_scale(self):
        for flag, value in (("--steps", "0"), ("--steps", "201"), ("--cfg-scale", "0.5"), ("--cfg-scale", "15.1"), ("--cfg-scale", "nan")):
            with self.subTest(flag=flag, value=value):
                with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as error:
                    generate_clip.arguments(self.generation_args() + [flag, value])
                self.assertEqual(error.exception.code, 2)

    def test_rejects_a_clip_description_that_cannot_fit_alongside_the_meter(self):
        class Tokenizer:
            is_fast = True

            def __call__(self, text, **_):
                return {"input_ids": text.split()}

        args = generate_clip.arguments(self.generation_args())
        conditioner = SimpleNamespace(tokenizer=Tokenizer(), max_length=5)
        with self.assertRaisesRegex(ValueError, "encoder.*token limit"):
            generate_clip.conditioned_prompt(args, conditioner)


if __name__ == "__main__":
    unittest.main()

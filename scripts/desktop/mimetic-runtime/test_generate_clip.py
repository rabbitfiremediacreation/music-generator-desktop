import contextlib
import io
import unittest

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


if __name__ == "__main__":
    unittest.main()

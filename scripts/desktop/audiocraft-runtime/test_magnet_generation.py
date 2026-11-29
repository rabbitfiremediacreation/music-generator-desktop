import argparse
import unittest
from unittest.mock import Mock

import magnet_generation as magnet


class MagnetGenerationTest(unittest.TestCase):
    def test_api_defaults_match_pinned_audiocraft_magnet_init(self):
        self.assertEqual(magnet.AUDIOCRAFT_VERSION, "1.3.0")
        self.assertEqual(magnet.AUDIOCRAFT_REVISION, "72cb16f9fb239e9cf03f7bd997198c7d7a67a01c")
        self.assertEqual(magnet.PRECISION, "PyTorch")
        self.assertEqual(magnet.DEVICE, "cpu")
        self.assertEqual(magnet.DURATION_SECONDS, 30.0)
        self.assertEqual(magnet.CODEBOOK_STAGES, 4)
        self.assertEqual(
            magnet.API_DEFAULTS,
            {
                "use_sampling": True,
                "top_k": 0,
                "top_p": 0.9,
                "temperature": 3.0,
                "max_cfg_coef": 10.0,
                "min_cfg_coef": 1.0,
                "decoding_steps": [20, 10, 10, 10],
                "span_arrangement": "nonoverlap",
            },
        )
        self.assertEqual(magnet.RECOMMENDED_30S["decoding_steps"], [60, 10, 10, 10])
        self.assertEqual(magnet.RECOMMENDED_30S["span_arrangement"], "stride1")

    def test_omitted_fields_keep_the_previous_runner_defaults(self):
        self.assertEqual(magnet.effective({}), magnet.API_DEFAULTS)
        self.assertEqual(magnet.effective({"caption": "jazz", "seed": 7}), magnet.API_DEFAULTS)
        self.assertEqual(
            magnet.effective({"magnet": {"temperature": 1.5}})["temperature"],
            1.5,
        )
        self.assertEqual(
            magnet.effective({"magnet": {"temperature": 1.5}})["decoding_steps"],
            [20, 10, 10, 10],
        )

    def test_rejects_invalid_duration_stages_and_sampling(self):
        with self.assertRaisesRegex(magnet.MagnetError, "magnet_invalid_duration"):
            magnet.validate_job({"duration": 29, "seed": 1})
        with self.assertRaisesRegex(magnet.MagnetError, "magnet_invalid_seed"):
            magnet.validate_job({"duration": 30, "seed": -1})
        with self.assertRaisesRegex(magnet.MagnetError, "magnet_invalid_temperature"):
            magnet.validate({"temperature": -0.1})
        with self.assertRaisesRegex(magnet.MagnetError, "magnet_invalid_top_p"):
            magnet.validate({"top_p": 1.1})
        with self.assertRaisesRegex(magnet.MagnetError, "magnet_invalid_decoding_steps"):
            magnet.validate({"decoding_steps": [20, 10, 10]})
        with self.assertRaisesRegex(magnet.MagnetError, "magnet_invalid_decoding_steps"):
            magnet.validate({"decoding_steps": [0, 10, 10, 10]})
        with self.assertRaisesRegex(magnet.MagnetError, "magnet_invalid_span_arrangement"):
            magnet.validate({"span_arrangement": "overlap"})
        with self.assertRaisesRegex(magnet.MagnetError, "magnet_invalid_cfg_anneal"):
            magnet.validate({"min_cfg_coef": 5, "max_cfg_coef": 4})

    def test_non_default_temperature_and_stages_reach_set_generation_params(self):
        model = Mock()
        kwargs = magnet.apply(model, magnet.NON_DEFAULT_REGRESSION)
        model.set_generation_params.assert_called_once_with(
            use_sampling=True,
            top_k=0,
            top_p=0.9,
            temperature=1.5,
            max_cfg_coef=10.0,
            min_cfg_coef=1.0,
            decoding_steps=[60, 10, 10, 10],
            span_arrangement="stride1",
        )
        self.assertEqual(kwargs["temperature"], 1.5)
        self.assertNotEqual(kwargs["temperature"], magnet.API_DEFAULTS["temperature"])
        self.assertNotEqual(kwargs["decoding_steps"], magnet.API_DEFAULTS["decoding_steps"])
        self.assertNotIn("duration", kwargs)
        self.assertNotIn("temp", kwargs)

    def test_cli_and_job_argv_forward_the_non_default_regression(self):
        parser = magnet.add_all_cli_arguments(argparse.ArgumentParser())
        args = parser.parse_args(magnet.cli_flags(magnet.NON_DEFAULT_REGRESSION))
        self.assertEqual(magnet.from_args(args)["temperature"], 1.5)
        self.assertEqual(magnet.from_args(args)["decoding_steps"], "60,10,10,10")
        self.assertEqual(magnet.from_args(args)["span_arrangement"], "stride1")
        self.assertEqual(magnet.effective(magnet.from_args(args))["decoding_steps"], [60, 10, 10, 10])

        argv = magnet.runner_argv(
            "/models AudioCraft",
            {
                "caption": "Bright instrumental disco; bass & drums",
                "duration": 30,
                "seed": 42,
                "magnet": magnet.NON_DEFAULT_REGRESSION,
            },
        )
        self.assertEqual(argv[0:4], ["--profile", "magnet-small-30secs", "--models-dir", "/models AudioCraft"])
        self.assertEqual(argv[4], "--prompt=Bright instrumental disco; bass & drums")
        self.assertEqual(argv[5:9], ["--duration", "30.0", "--seed", "42"])
        self.assertIn("--temperature", argv)
        self.assertEqual(argv[argv.index("--temperature") + 1], "1.5")
        self.assertEqual(argv[argv.index("--decoding-steps") + 1], "60,10,10,10")
        self.assertEqual(argv[argv.index("--span-arrangement") + 1], "stride1")

        stored = {"caption": "piano", "duration": 30, "seed": 7}
        magnet.persist_effective(stored)
        self.assertEqual(stored["magnet"]["temperature"], 3.0)
        self.assertEqual(stored["magnet"]["decoding_steps"], [20, 10, 10, 10])


if __name__ == "__main__":
    unittest.main()

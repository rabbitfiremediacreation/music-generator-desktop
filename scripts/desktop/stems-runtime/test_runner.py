import contextlib
import io
import json
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

import runner


class LifelineTest(unittest.TestCase):
    def test_windows_observes_pipe_closure_without_blocking_on_stdin(self):
        peek = mock.Mock(side_effect=[(0, 0), BrokenPipeError()])
        pipe_api = SimpleNamespace(PeekNamedPipe=peek)
        file_api = SimpleNamespace(get_osfhandle=mock.Mock(return_value=42))
        with (
            mock.patch.object(sys, "platform", "win32"),
            mock.patch.dict(sys.modules, {"_winapi": pipe_api, "msvcrt": file_api}),
            mock.patch("time.sleep") as sleep,
            mock.patch.object(runner.os, "read") as read,
            mock.patch.object(runner.os, "_exit", side_effect=SystemExit) as exit_process,
        ):
            with self.assertRaises(SystemExit):
                runner.watch_parent()
        file_api.get_osfhandle.assert_called_once_with(0)
        self.assertEqual(peek.call_args_list, [mock.call(42), mock.call(42)])
        sleep.assert_called_once()
        read.assert_not_called()
        exit_process.assert_called_once_with(1)


class InferenceDeviceTest(unittest.TestCase):
    def test_prefers_mps_when_pytorch_reports_a_usable_metal_device(self):
        self.assertEqual(runner.inference_device(None, mps_available=True), "mps")
        self.assertEqual(runner.inference_device("auto", mps_available=True), "mps")

    def test_keeps_cpu_on_devices_without_metal(self):
        self.assertEqual(runner.inference_device(None, mps_available=False), "cpu")
        self.assertEqual(runner.inference_device("mps", mps_available=False), "cpu")

    def test_honors_an_explicit_cpu_request(self):
        self.assertEqual(runner.inference_device("cpu", mps_available=True), "cpu")

    def test_rejects_unknown_devices(self):
        with self.assertRaisesRegex(ValueError, "Unsupported stem device"):
            runner.inference_device("vulkan", mps_available=True)

    def test_uses_cuda_only_when_pytorch_reports_a_device(self):
        self.assertEqual(runner.inference_device("auto", False, True), "cuda")
        self.assertEqual(runner.inference_device("cuda", False, False), "cpu")


class CpuFallbackTest(unittest.TestCase):
    def run_quietly(self, estimate, device, reset):
        stdout, stderr = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            result = runner.estimate_with_cpu_fallback(estimate, device, reset)
        return result, [json.loads(line) for line in stdout.getvalue().splitlines()], stderr.getvalue()

    def test_returns_the_mps_estimate_without_touching_the_cpu(self):
        estimate, reset = mock.Mock(return_value="stems"), mock.Mock()
        result, events, _ = self.run_quietly(estimate, "mps", reset)
        self.assertEqual(result, "stems")
        estimate.assert_called_once_with("mps")
        reset.assert_not_called()
        self.assertEqual(events, [])

    def test_repeats_a_failed_mps_run_on_the_cpu_from_the_same_seed(self):
        estimate = mock.Mock(side_effect=[NotImplementedError("aten::op is not implemented for MPS"), "stems"])
        reset = mock.Mock()
        result, events, log = self.run_quietly(estimate, "mps", reset)
        self.assertEqual(result, "stems")
        self.assertEqual(estimate.call_args_list, [mock.call("mps"), mock.call("cpu")])
        reset.assert_called_once_with()
        self.assertEqual(events, [{"device": "cpu", "fallback": "NotImplementedError"}])
        self.assertIn("aten::op is not implemented for MPS", log)

    def test_also_falls_back_when_metal_runs_out_of_memory(self):
        estimate = mock.Mock(side_effect=[RuntimeError("MPS backend out of memory"), "stems"])
        result, events, _ = self.run_quietly(estimate, "mps", mock.Mock())
        self.assertEqual(result, "stems")
        self.assertEqual(events[0]["fallback"], "RuntimeError")

    def test_propagates_cpu_failures(self):
        estimate = mock.Mock(side_effect=RuntimeError("broken"))
        with self.assertRaisesRegex(RuntimeError, "broken"):
            self.run_quietly(estimate, "cpu", mock.Mock())
        estimate.assert_called_once_with("cpu")

    def test_does_not_retry_input_validation_errors(self):
        estimate = mock.Mock(side_effect=ValueError("Source contains invalid samples"))
        with self.assertRaises(ValueError):
            self.run_quietly(estimate, "mps", mock.Mock())
        estimate.assert_called_once_with("mps")


class VerifiedSegmentsTest(unittest.TestCase):
    def setUp(self):
        self.stats = {"verified": 0, "majority": 0, "recomputed": 0}
        self.reference = mock.Mock(return_value="cpu-estimate")

    def test_accepts_a_segment_when_two_accelerator_passes_agree_bit_for_bit(self):
        forward = mock.Mock(side_effect=["estimate", "estimate"])
        run = runner.verified_segments(forward, self.reference, lambda a, b: a == b, self.stats)
        self.assertEqual(run("segment"), "estimate")
        self.assertEqual(forward.call_args_list, [mock.call("segment"), mock.call("segment")])
        self.reference.assert_not_called()
        self.assertEqual(self.stats, {"verified": 1, "majority": 0, "recomputed": 0})

    def test_accepts_the_majority_when_a_third_pass_matches_one_of_the_first_two(self):
        for passes in (["estimate", "corrupted", "estimate"], ["corrupted", "estimate", "estimate"]):
            with self.subTest(passes=passes):
                stats = {"verified": 0, "majority": 0, "recomputed": 0}
                forward = mock.Mock(side_effect=passes)
                run = runner.verified_segments(forward, self.reference, lambda a, b: a == b, stats)
                self.assertEqual(run("segment"), "estimate")
                self.assertEqual(forward.call_count, 3)
                self.reference.assert_not_called()
                self.assertEqual(stats, {"verified": 0, "majority": 1, "recomputed": 0})

    def test_recomputes_a_segment_on_the_cpu_when_three_passes_disagree(self):
        forward = mock.Mock(side_effect=["estimate", "corrupted", "garbled"])
        run = runner.verified_segments(forward, self.reference, lambda a, b: a == b, self.stats)
        self.assertEqual(run("segment"), "cpu-estimate")
        self.reference.assert_called_once_with("segment")
        self.assertEqual(self.stats, {"verified": 0, "majority": 0, "recomputed": 1})


if __name__ == "__main__":
    unittest.main()

import contextlib
import io
import unittest
from unittest import mock

import progress
from events import TrainingError


def bar(step, loss):
    return f"\rStep {step}, Epoch 0:  5%|5  | 1/20 [00:01<00:19, 1.00it/s, train/loss={loss}, train/lr=1.000e-04]"


class ProgressStreamTest(unittest.TestCase):
    def setUp(self):
        patch = mock.patch.object(progress, "report")
        self.report = patch.start()
        self.addCleanup(patch.stop)

    def test_reports_every_step_once(self):
        stream = progress.ProgressStream(0, 20)
        for text in ("\rStep 0, Epoch 0:  0%|", bar(0, 1.5), bar(1, 1.5), bar(1, 1.25), bar(2, 1.25)):
            stream.write(text)
        self.assertEqual(
            [(call.kwargs["completed"], call.kwargs["loss"]) for call in self.report.call_args_list],
            [(1, 1.5), (2, 1.25)],
        )

    def test_continues_after_the_restored_step(self):
        stream = progress.ProgressStream(10, 20)
        stream.write(bar(10, 1.5))
        self.report.assert_not_called()
        stream.write(bar(11, 1.5))
        self.report.assert_called_once_with("progress", phase="train", completed=11, total=20, loss=1.5)

    def test_stops_when_the_loss_is_not_a_number(self):
        with self.assertRaises(TrainingError) as raised:
            progress.ProgressStream(0, 20).write(bar(1, "nan"))
        self.assertEqual(raised.exception.code, "training_diverged")

    def test_passes_other_output_to_the_log(self):
        log = io.StringIO()
        with contextlib.redirect_stderr(log):
            progress.ProgressStream(0, 20).write("lora: 140 layers\n")
        self.assertEqual(log.getvalue(), "lora: 140 layers\n")


if __name__ == "__main__":
    unittest.main()

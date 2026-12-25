import contextlib
import io
import signal
import unittest

import progress
from common import stop
from common.testing import FolderTest, reported_events


def bar(step, loss):
    return f"\rStep {step}, Epoch 0:  5%|5  | 1/20 [00:01<00:19, 1.00it/s, train/loss={loss}, train/lr=1.000e-04]"


class ProgressStreamTest(FolderTest):
    def setUp(self):
        super().setUp()
        stop.listen()

    def write(self, completed, *texts):
        stream = progress.ProgressStream(completed, 20)
        with reported_events() as reported:
            for text in texts:
                stream.write(text)
        return [(event["completed"], event["loss"]) for event in reported]

    def test_reports_every_step_once(self):
        texts = ("\rStep 0, Epoch 0:  0%|", bar(0, 1.5), bar(1, 1.5), bar(1, 1.25), bar(2, 1.25))
        self.assertEqual(self.write(0, *texts), [(1, 1.5), (2, 1.25)])

    def test_continues_after_the_restored_step(self):
        self.assertEqual(self.write(10, bar(10, 1.5), bar(11, 1.5)), [(11, 1.5)])

    def test_stops_when_the_loss_is_not_a_number(self):
        self.assert_code("training_diverged", self.write, 0, bar(1, "nan"))

    def test_interrupts_the_trainer_only_after_a_finished_step(self):
        self.write(0, bar(0, 1.5))
        signal.raise_signal(signal.SIGTERM)
        self.write(0, bar(0, 1.5), "\n")
        with self.assertRaises(KeyboardInterrupt):
            self.write(0, bar(1, 1.5))

    def test_passes_other_output_to_the_log(self):
        log = io.StringIO()
        with contextlib.redirect_stderr(log):
            progress.ProgressStream(0, 20).write("lora: 140 layers\n")
        self.assertEqual(log.getvalue(), "lora: 140 layers\n")


if __name__ == "__main__":
    unittest.main()

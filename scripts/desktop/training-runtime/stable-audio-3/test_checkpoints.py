import tempfile
import unittest
from pathlib import Path
from unittest import mock

import checkpoints
from events import TrainingError


class CheckpointsTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name) / "checkpoints"
        patch = mock.patch.object(checkpoints, "report")
        self.report = patch.start()
        self.addCleanup(patch.stop)
        self.checkpoints = checkpoints.Checkpoints(self.folder)

    def save(self, step):
        self.checkpoints.save(step, lambda path: path.write_text(str(step)))

    def test_continues_with_the_highest_step(self):
        self.checkpoints.bind({"items": ["a"]})
        self.assertIsNone(self.checkpoints.latest())
        for step in (5, 10, 9):
            self.save(step)
        self.checkpoints.bind({"items": ["a"]})
        step, path = self.checkpoints.latest()
        self.assertEqual((step, path.read_text()), (10, "10"))
        self.report.assert_called_with("checkpoint", step=9)

    def test_refuses_checkpoints_of_other_inputs(self):
        self.checkpoints.bind({"items": ["a"]})
        self.save(5)
        with self.assertRaises(TrainingError) as raised:
            self.checkpoints.bind({"items": ["b"]})
        self.assertEqual(raised.exception.code, "checkpoint_mismatch")

    def test_accepts_new_inputs_before_the_first_checkpoint(self):
        self.checkpoints.bind({"items": ["a"]})
        self.checkpoints.bind({"items": ["b"]})
        self.save(5)
        self.checkpoints.bind({"items": ["b"]})

    def test_ignores_a_checkpoint_that_was_interrupted_while_writing(self):
        self.checkpoints.bind({})
        self.save(5)

        def interrupted(path):
            path.write_text("half")
            raise KeyboardInterrupt

        with self.assertRaises(KeyboardInterrupt):
            self.checkpoints.save(10, interrupted)
        self.assertEqual(self.checkpoints.latest()[0], 5)


if __name__ == "__main__":
    unittest.main()

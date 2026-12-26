import subprocess
import sys
import unittest
from pathlib import Path
from unittest import mock

from common import stop
from common.events import TrainingError
from common.testing import FolderTest


class CliTest(FolderTest):
    def fail_with(self, error):
        return self.run_command(["probe"], probe=mock.Mock(side_effect=error))

    def test_passes_the_checked_request_to_the_trainer(self):
        train = mock.Mock()
        self.assertEqual(self.run_command(["train", str(self.write_request())], train), (0, []))
        self.assertEqual(train.call_args.args[0].items[0].audio, self.audio)

    def test_refuses_unknown_commands(self):
        for arguments in ([], ["train"], ["sing"]):
            self.assertEqual(self.run_command(arguments), (1, [{"type": "error", "code": "invalid_request"}]))

    def test_reports_known_failures_with_their_song(self):
        self.assertEqual(
            self.fail_with(TrainingError("audio_unreadable", 3)),
            (1, [{"type": "error", "code": "audio_unreadable", "item": 3}]),
        )

    def test_tells_exhausted_memory_from_other_failures_and_hides_their_text(self):
        for error, code in (
            (RuntimeError("MPS backend out of memory"), "out_of_memory"),
            (RuntimeError("[METAL] Command buffer execution failed: Insufficient Memory"), "out_of_memory"),
            (MemoryError(), "out_of_memory"),
            (RuntimeError("/private/path"), "training_failed"),
        ):
            with self.subTest(error=error):
                self.assertEqual(self.fail_with(error), (1, [{"type": "error", "code": code}]))

    def test_a_stop_is_neither_a_result_nor_an_error(self):
        self.assertEqual(self.fail_with(stop.Stopped), (143, []))

    def test_leaves_without_the_teardown_that_can_crash(self):
        script = "import atexit, os; from common import cli; atexit.register(os.abort); cli.leave(0)"
        result = subprocess.run([sys.executable, "-c", script], cwd=Path(__file__).parents[1])
        self.assertEqual(result.returncode, 0)


if __name__ == "__main__":
    unittest.main()

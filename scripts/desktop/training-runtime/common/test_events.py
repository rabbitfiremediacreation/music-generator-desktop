import subprocess
import sys
import unittest
from pathlib import Path
from unittest import mock

from common import events
from common.events import TrainingError, failure
from common.testing import reported_events


class EventsTest(unittest.TestCase):
    def test_keeps_other_output_away_from_the_events(self):
        script = (
            "import os; from common import events; events.claim_stdout(); print('python', flush=True);"
            "os.write(1, b'native'); events.report('checkpoint', step=5)"
        )
        result = subprocess.run(
            [sys.executable, "-c", script], cwd=Path(__file__).parents[1], capture_output=True, text=True, check=True,
        )
        self.assertEqual(result.stdout, '{"type": "checkpoint", "step": 5}\n')
        self.assertEqual(result.stderr, "python\nnative")

    def test_names_the_song_of_a_failure_only_if_there_is_one(self):
        with reported_events() as reported:
            failure(TrainingError("audio_unreadable", 0))
            failure(TrainingError("base_missing"))
        self.assertEqual(reported, [
            {"type": "error", "code": "audio_unreadable", "item": 0}, {"type": "error", "code": "base_missing"},
        ])

    def test_goes_on_when_the_app_is_gone(self):
        with mock.patch.object(events, "_stream", mock.Mock(flush=mock.Mock(side_effect=BrokenPipeError))):
            events.progress("train", 1, 2)


if __name__ == "__main__":
    unittest.main()

import os
import signal
import time
import unittest
from unittest import mock

from common import stop
from common.testing import FolderTest


class StopTest(FolderTest):
    def test_ends_the_preparation_at_once(self):
        stop.listen()
        with self.assertRaises(stop.Stopped):
            signal.raise_signal(signal.SIGTERM)

    def test_waits_for_the_running_step_during_training(self):
        stop.listen()
        stop.defer()
        stop.check()
        signal.raise_signal(signal.SIGTERM)
        self.assertTrue(stop.requested())
        self.assertRaises(stop.Stopped, stop.check)

    def test_treats_the_closed_lifeline_like_a_signal(self):
        lifeline, app = os.pipe()
        self.addCleanup(os.close, lifeline)
        read = os.read
        with (
            mock.patch.dict(os.environ, MUSIC_TRAINING_LIFELINE="1"),
            mock.patch("os.read", lambda _, size: read(lifeline, size)),
            self.assertRaises(stop.Stopped),
        ):
            stop.listen()
            os.close(app)
            for _ in range(500):
                time.sleep(0.01)


if __name__ == "__main__":
    unittest.main()

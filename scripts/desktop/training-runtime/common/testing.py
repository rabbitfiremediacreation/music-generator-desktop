"""Helpers for the tests of the runners."""

import contextlib
import io
import json
import signal
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from common import cli, events
from common.events import TrainingError

OPTIONS = {
    "rank": 16, "alpha": 32, "steps": 10, "learning_rate": 1e-4, "batch_size": 1, "seed": 42, "checkpoint_every": 5,
}


@contextlib.contextmanager
def reported_events():
    """Collect the reported events in a list. It is complete after the block."""
    output, reported = io.StringIO(), []
    with mock.patch.object(events, "_stream", output):
        yield reported
    reported.extend(map(json.loads, output.getvalue().splitlines()))


class FolderTest(unittest.TestCase):
    """A test with a temporary folder that contains one song."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name).resolve()
        self.audio = self.folder / "song.wav"
        self.audio.write_bytes(b"audio")
        self.addCleanup(signal.signal, signal.SIGTERM, signal.getsignal(signal.SIGTERM))

    def write_request(self, item=None, options=None, **fields):
        request = {
            **{name: str(self.folder / name) for name in ("base", "work", "output")},
            "items": [{"audio": str(self.audio), "caption": "warm piano", **(item or {})}],
            "options": OPTIONS | (options or {}), **fields,
        }
        path = self.folder / "request.json"
        path.write_text(json.dumps(request), encoding="utf-8")
        return path

    def assert_code(self, code, call, *arguments):
        with self.assertRaises(TrainingError) as raised:
            call(*arguments)
        self.assertEqual(raised.exception.code, code)
        return raised.exception

    def run_command(self, arguments, train=None, probe=None):
        """Return the exit code and the events of a runner."""
        with reported_events() as reported, contextlib.redirect_stderr(io.StringIO()):
            code = cli.run(arguments, train, probe)
        return code, reported

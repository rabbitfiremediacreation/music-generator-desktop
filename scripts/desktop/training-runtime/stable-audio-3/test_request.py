import json
import tempfile
import unittest
from pathlib import Path

import request
from events import TrainingError

OPTIONS = {
    "rank": 16, "alpha": 16, "steps": 10, "learning_rate": 1e-4,
    "batch_size": 1, "seed": 42, "checkpoint_every": 5,
}


def request_data(**changes):
    return {
        "base": "base", "work": "work", "output": "output", "options": OPTIONS,
        "items": [{"audio": "a.wav", "caption": "warm piano"}], **changes,
    }


class TrainingTextTest(unittest.TestCase):
    def test_matches_the_text_the_app_sends_for_generation(self):
        self.assertEqual(
            request.training_text({"caption": " warm piano | tape "}),
            "TrackType: Music, VocalType: Instrumental, warm piano , tape",
        )

    def test_adds_trigger_tempo_and_key_but_no_lyrics(self):
        item = {"caption": "warm piano", "bpm": 92.0, "key": "A minor", "lyrics": "la la", "language": "en"}
        self.assertEqual(
            request.training_text(item, "zorblax"),
            "TrackType: Music, VocalType: Instrumental, zorblax, warm piano, 92 BPM, A minor",
        )


class LoadTest(unittest.TestCase):
    def load(self, data):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "request.json"
            path.write_text(json.dumps(data), encoding="utf-8")
            return request.load(path)

    def test_reads_a_complete_request(self):
        job = self.load(request_data(trigger="zorblax"))
        self.assertEqual(job.items[0].audio, Path("a.wav"))
        self.assertIn("zorblax", job.items[0].text)
        self.assertEqual(job.options.steps, 10)

    def test_rejects_incomplete_or_impossible_requests(self):
        for changes in (
            {"items": []},
            {"items": [{"audio": "a.wav"}]},
            {"items": [{"audio": "a.wav", "caption": "  "}]},
            {"options": {**OPTIONS, "rank": 0}},
            {"options": {**OPTIONS, "steps": 2.5}},
            {"options": {**OPTIONS, "learning_rate": -1}},
            {"options": {**OPTIONS, "surprise": 1}},
        ):
            with self.subTest(changes=changes), self.assertRaises(TrainingError) as raised:
                self.load(request_data(**changes))
            self.assertEqual(raised.exception.code, "invalid_request")


if __name__ == "__main__":
    unittest.main()

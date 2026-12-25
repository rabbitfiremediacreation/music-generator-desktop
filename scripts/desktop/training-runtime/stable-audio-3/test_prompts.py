import unittest
from pathlib import Path

from common.request import Item
from prompts import prompt


class PromptTest(unittest.TestCase):
    def test_matches_the_text_the_app_sends_for_generation(self):
        self.assertEqual(
            prompt(Item(Path("a.wav"), " warm piano | tape "), ""),
            "TrackType: Music, VocalType: Instrumental, warm piano , tape",
        )

    def test_adds_trigger_tempo_and_key_but_no_lyrics(self):
        item = Item(Path("a.wav"), "warm piano", lyrics="la la", language="en", bpm=92, key="A minor")
        self.assertEqual(
            prompt(item, "zorblax"),
            "TrackType: Music, VocalType: Instrumental, zorblax, warm piano, 92 BPM, A minor",
        )


if __name__ == "__main__":
    unittest.main()

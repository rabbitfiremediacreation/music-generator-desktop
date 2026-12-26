import unittest

from common import songs
from common.events import TrainingError
from common.request import load_request
from common.testing import FolderTest, reported_events

RELEASE = {"revision": "abc", "files": {}}


class IdentifyTest(FolderTest):
    def identify(self, *captions):
        items = [{"audio": str(self.audio), "caption": caption} for caption in captions]
        request = load_request(self.write_request(items=items))
        with reported_events() as self.reported:
            return songs.identify(request, RELEASE, lambda item: item.caption)

    def test_a_corrected_caption_changes_only_its_own_key(self):
        before, after = self.identify("piano", "organ"), self.identify("piano", "flute")
        self.assertEqual(before[0], after[0])
        self.assertNotEqual(before[1], after[1])
        self.assertEqual([event["completed"] for event in self.reported], [0, 1, 2])

    def test_follows_the_content_of_a_song_and_not_its_name(self):
        before = self.identify("piano")
        self.audio = self.audio.rename(self.folder / "renamed.wav")
        self.assertEqual(self.identify("piano"), before)
        self.audio.write_bytes(b"changed")
        self.assertNotEqual(self.identify("piano"), before)

    def test_names_a_missing_song(self):
        self.audio.unlink()
        self.assertEqual(self.assert_code("audio_unreadable", self.identify, "piano").item, 0)


class FillTest(FolderTest):
    class Cache(dict):
        store = dict.__setitem__

    def fill(self, cache, items, load_encoder):
        with reported_events() as self.reported:
            songs.fill(cache, items, [f"key-{item}" for item in items], load_encoder)

    def test_encodes_only_missing_songs(self):
        cache = self.Cache({"key-a": "kept"})
        self.fill(cache, ["a", "b"], lambda: str.upper)
        self.assertEqual(cache, {"key-a": "kept", "key-b": "B"})
        self.assertEqual([(event["phase"], event["completed"]) for event in self.reported], [("cache", 1), ("cache", 2)])

    def test_loads_no_encoder_for_a_complete_cache(self):
        self.fill(self.Cache({"key-a": "kept"}), ["a"], lambda: self.fail("loaded"))
        self.assertEqual(self.reported, [{"type": "progress", "phase": "cache", "completed": 1, "total": 1}])

    def test_names_the_song_that_cannot_be_encoded(self):
        def encode(item):
            if item == "b":
                raise TrainingError("audio_too_long")

        failure = self.assert_code("audio_too_long", self.fill, self.Cache(), ["a", "b"], lambda: encode)
        self.assertEqual(failure.item, 1)


if __name__ == "__main__":
    unittest.main()

import unittest

from common.request import Item, load_request
from common.testing import FolderTest


class RequestTest(FolderTest):
    def test_missing_lyrics_mean_an_instrumental(self):
        request = load_request(self.write_request({"lyrics": "", "bpm": None}, trigger=" zqblip "))
        self.assertEqual(request.items[0], Item(self.audio, "warm piano"))
        self.assertEqual(request.items[0].lyrics, "[Instrumental]")
        self.assertEqual(request.trigger, "zqblip")

    def test_rejects_values_a_trainer_or_an_adapter_loader_cannot_use(self):
        for item, options in (
            ({"caption": " "}, {}), ({"bpm": "fast"}, {}), ({"genre": "jazz"}, {}),
            ({}, {"rank": 513}), ({}, {"alpha": 0.5}), ({}, {"steps": 0}), ({}, {"steps": 2.5}),
            ({}, {"learning_rate": 0}), ({}, {"epochs": 3}),
        ):
            with self.subTest(item=item, options=options):
                self.assert_code("invalid_request", load_request, self.write_request(item, options))

    def test_leaves_recordings_alone_that_are_only_to_be_measured(self):
        held_out = [{"audio": "/other.wav", "caption": "a waltz"}]
        measured = load_request(self.write_request(held_out=held_out))
        self.assertEqual(measured, load_request(self.write_request()))

    def test_rejects_an_empty_dataset_and_broken_files(self):
        self.assert_code("invalid_request", load_request, self.write_request(items=[]))
        self.assert_code("invalid_request", load_request, self.write_request(items=[{"audio": "song.wav"}]))
        self.assert_code("invalid_request", load_request, self.folder / "absent.json")


if __name__ == "__main__":
    unittest.main()

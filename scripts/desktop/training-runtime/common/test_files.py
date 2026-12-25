import unittest
from unittest import mock

from common import files
from common.testing import FolderTest


class ReplacingTest(FolderTest):
    def test_keeps_the_previous_file_when_writing_fails(self):
        target = self.folder / "state.npz"
        target.write_text("old")
        with self.assertRaises(KeyboardInterrupt), files.replacing(target) as temporary:
            self.assertEqual(temporary.suffix, target.suffix)
            temporary.write_text("half")
            raise KeyboardInterrupt
        self.assertEqual(target.read_text(), "old")
        self.assertFalse(temporary.exists())


class ShareTest(FolderTest):
    def test_uses_the_space_once_and_can_be_repeated(self):
        target = self.folder / "output" / "copy.wav"
        for _ in range(2):
            files.share(self.audio, target)
            self.assertTrue(target.samefile(self.audio))
        self.assertEqual(list(target.parent.iterdir()), [target])

    def test_copies_where_links_are_impossible(self):
        target = self.folder / "copy.wav"
        with mock.patch("os.link", side_effect=OSError):
            files.share(self.audio, target)
        self.assertFalse(target.samefile(self.audio))
        self.assertEqual(target.read_bytes(), b"audio")


if __name__ == "__main__":
    unittest.main()

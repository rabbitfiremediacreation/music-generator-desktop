import unittest
from importlib.util import find_spec

from common import audio
from common.testing import FolderTest


class AudioTest(FolderTest):
    def test_names_a_file_that_cannot_be_decoded(self):
        def read(_):
            raise RuntimeError("unknown format")

        self.assert_code("audio_unreadable", audio.decode, read, self.audio)

    @unittest.skipUnless(find_spec("numpy"), "needs NumPy")
    def test_accepts_one_second_to_ten_minutes_of_finite_samples(self):
        for seconds in (1, 600):
            audio.check([0.0], seconds)
        self.assert_code("audio_unreadable", audio.check, [0.0], 0.9)
        self.assert_code("audio_unreadable", audio.check, [float("nan")], 10)
        self.assert_code("audio_too_long", audio.check, [0.0], 600.1)


if __name__ == "__main__":
    unittest.main()

import unittest

from common import base, files
from common.testing import FolderTest


class BaseTest(FolderTest):
    def test_accepts_only_the_pinned_release(self):
        release = {"files": {"song.wav": {"bytes": 5, "sha256": files.sha256(self.audio)}}}
        base.verify(release, self.folder)
        self.audio.write_bytes(b"other")
        self.assert_code("base_mismatch", base.verify, release, self.folder)
        self.audio.unlink()
        self.assert_code("base_missing", base.verify, release, self.folder)


if __name__ == "__main__":
    unittest.main()

import sys
import unittest

from common.memory import peak_footprint


@unittest.skipUnless(sys.platform == "darwin", "reads a counter of macOS")
class MemoryTest(unittest.TestCase):
    def test_counts_what_the_process_needed(self):
        before = peak_footprint()
        block = bytearray(b"x" * 64 * 1024 * 1024)
        self.assertGreater(peak_footprint(), before + len(block) // 2)


if __name__ == "__main__":
    unittest.main()

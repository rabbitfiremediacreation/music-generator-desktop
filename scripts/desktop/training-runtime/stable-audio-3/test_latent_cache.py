import json
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from common.testing import FolderTest
from latent_cache import Cache


class CacheTest(FolderTest):
    def setUp(self):
        super().setUp()
        numpy = SimpleNamespace(save=lambda path, latents: Path(path).write_bytes(latents))
        patch = mock.patch.dict("sys.modules", {"numpy": numpy})
        patch.start()
        self.addCleanup(patch.stop)

    def cache(self, *keys):
        return Cache(self.folder / "cache", keys)

    def store(self, cache, key, frames=4):
        cache.store(key, (b"latents", {"latent_shape": [256, frames]}))

    def test_drops_entries_the_trainer_must_not_read(self):
        cache = self.cache("a", "b")
        self.store(cache, "a")
        self.store(cache, "b")
        cache = self.cache("b", "c")
        self.assertEqual([key in cache for key in ("a", "b", "c")], [False, True, False])
        self.assertEqual(sorted(path.name for path in cache.folder.iterdir()), ["b.json", "b.npy"])

    def test_an_interrupted_entry_is_missing(self):
        cache = self.cache("a")
        with mock.patch.object(json, "dumps", side_effect=KeyboardInterrupt), self.assertRaises(KeyboardInterrupt):
            self.store(cache, "a")
        self.assertNotIn("a", cache)

    def test_knows_the_longest_clip(self):
        cache = self.cache("a", "b")
        self.store(cache, "a", 6)
        self.store(cache, "b", 4)
        self.assertEqual(cache.longest(), 6)


if __name__ == "__main__":
    unittest.main()

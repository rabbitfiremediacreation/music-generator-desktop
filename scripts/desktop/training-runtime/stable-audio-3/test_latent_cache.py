import json
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

import latent_cache
from events import TrainingError
from request import Item


class LatentCacheTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.cache = self.root / "cache"
        self.encoded = []
        numpy = SimpleNamespace(save=lambda path, latents: Path(path).write_bytes(latents))
        for patch in (
            mock.patch.dict("sys.modules", {"numpy": numpy}),
            mock.patch.object(latent_cache, "report"),
        ):
            patch.start()
            self.addCleanup(patch.stop)

    def clip(self, name, content, text):
        path = self.root / name
        path.write_bytes(content)
        return Item(path, text)

    def encode(self, item):
        self.encoded.append(item.text)
        return b"latents", {"prompt": item.text, "latent_shape": [256, len(item.text)]}

    def fill(self, *items):
        self.encoded.clear()
        latent_cache.fill(self.cache, latent_cache.keys(items), self.encode)

    def test_encodes_only_the_entry_with_a_corrected_caption(self):
        first, second = self.clip("a.wav", b"a", "one"), self.clip("b.wav", b"b", "two")
        self.fill(first, second)
        self.assertEqual(self.encoded, ["one", "two"])
        self.fill(first, Item(second.audio, "three"))
        self.assertEqual(self.encoded, ["three"])
        prompts = {json.loads(path.read_text())["prompt"] for path in self.cache.glob("*.json")}
        self.assertEqual(prompts, {"one", "three"})
        self.assertEqual(len(list(self.cache.glob("*.npy"))), 2)

    def test_follows_the_content_of_a_clip_and_not_its_name(self):
        self.fill(self.clip("a.wav", b"a", "one"))
        self.fill(self.clip("renamed.wav", b"a", "one"))
        self.assertEqual(self.encoded, [])
        self.fill(self.clip("renamed.wav", b"changed", "one"))
        self.assertEqual(self.encoded, ["one"])

    def test_encodes_an_interrupted_entry_again(self):
        item = self.clip("a.wav", b"a", "one")
        self.fill(item)
        next(self.cache.glob("*.json")).unlink()
        self.fill(item)
        self.assertEqual(self.encoded, ["one"])

    def test_reports_the_longest_clip(self):
        self.fill(self.clip("a.wav", b"a", "one"), self.clip("b.wav", b"b", "longer"))
        self.assertEqual(latent_cache.longest(self.cache), 6)

    def test_names_a_missing_clip(self):
        with self.assertRaises(TrainingError) as raised:
            latent_cache.keys([Item(self.root / "gone.wav", "one")])
        self.assertEqual(raised.exception.code, "audio_missing")


if __name__ == "__main__":
    unittest.main()

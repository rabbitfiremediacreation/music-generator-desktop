import json
import unittest
from importlib.util import find_spec
from pathlib import Path

import cache
import playlist
import prompts
from common.request import Item
from common.testing import FolderTest

HAS_RUNTIME = find_spec("torch") is not None and find_spec("acestep") is not None


class DescriptionTest(unittest.TestCase):
    def test_covers_every_text_and_the_trigger(self):
        item = Item(Path("song.wav"), "piano")
        described = cache.describe(item, "")
        self.assertNotEqual(described, cache.describe(Item(item.audio, "piano", "la la"), ""))
        self.assertNotEqual(described, cache.describe(item, "zqblip"))


class PlaylistTest(unittest.TestCase):
    def test_every_pass_plays_each_song_once_in_a_new_reproducible_order(self):
        songs = [playlist.song(position, 10, 42) for position in range(20)]
        self.assertEqual(sorted(songs[:10]), list(range(10)))
        self.assertEqual(sorted(songs[10:]), list(range(10)))
        self.assertNotEqual(songs[:10], songs[10:])
        self.assertEqual(songs, [playlist.song(position, 10, 42) for position in range(20)])


class PromptTest(unittest.TestCase):
    def test_lyrics_name_their_language_like_the_engine(self):
        item = Item(Path("song.wav"), "piano", "la la", "de")
        self.assertEqual(prompts.lyric_prompt(item), "# Languages\nde\n\n# Lyric\nla la<|endoftext|>")

    @unittest.skipUnless(HAS_RUNTIME, "needs the training runtime")
    def test_caption_carries_the_trigger_and_the_known_metadata(self):
        text = prompts.caption_prompt(Item(Path("song.wav"), "piano", bpm=90, key="C minor"), "zqblip", 20.9)
        self.assertTrue(text.startswith("# Instruction\nFill the audio semantic mask based on the given conditions:\n\n"))
        self.assertTrue(text.endswith(
            "# Caption\nzqblip, piano\n\n# Metas\n- bpm: 90\n- timesignature: N/A\n- keyscale: C minor\n"
            "- duration: 20 seconds\n<|endoftext|>\n"
        ))


@unittest.skipUnless(HAS_RUNTIME, "needs the training runtime")
class AdapterTest(FolderTest):
    def decoder(self):
        import torch
        from peft import LoraConfig, get_peft_model

        model = torch.nn.ModuleDict({"q_proj": torch.nn.Linear(4, 6)})
        model.forward = lambda value: model["q_proj"](value)
        return get_peft_model(model, LoraConfig(r=2, lora_alpha=4, target_modules=["q_proj"]))

    def test_exports_the_layout_and_base_the_app_expects(self):
        from safetensors.torch import load_file

        import adapter
        from model import RELEASE

        adapter.save(self.decoder(), self.folder)
        shapes = {name: tuple(tensor.shape) for name, tensor in load_file(self.folder / adapter.WEIGHTS).items()}
        prefix = "base_model.model.q_proj"
        self.assertEqual(shapes, {f"{prefix}.lora_A.weight": (2, 4), f"{prefix}.lora_B.weight": (6, 2)})
        written = json.loads((self.folder / adapter.CONFIG).read_text())
        self.assertEqual(written["base_model_name_or_path"], "ACE-Music/acestep-v15-sft")
        self.assertEqual(written["revision"], RELEASE["revision"])
        self.assertEqual((written["r"], written["lora_alpha"], written["target_modules"]), (2, 4, ["q_proj"]))

    def test_a_restored_adapter_has_the_same_weights(self):
        import torch

        import adapter

        saved, restored = self.decoder(), self.decoder()
        with torch.no_grad():
            saved.base_model.model["q_proj"].lora_B["default"].weight.fill_(0.1)
        adapter.save(saved, self.folder)
        adapter.restore(restored, self.folder)
        for before, after in zip(saved.parameters(), restored.parameters(), strict=True):
            if before.requires_grad:
                self.assertTrue(torch.equal(before, after))


@unittest.skipUnless(HAS_RUNTIME, "needs the training runtime")
class AudioTest(FolderTest):
    def test_reads_mono_as_48_khz_stereo(self):
        import numpy as np
        import soundfile

        from conditioning import read_audio

        soundfile.write(self.audio, np.zeros(44100, dtype=np.float32), 44100)
        self.assertEqual(tuple(read_audio(self.audio).shape), (2, 48000))
        self.audio.write_bytes(b"no audio")
        self.assert_code("audio_unreadable", read_audio, self.audio)


if __name__ == "__main__":
    unittest.main()

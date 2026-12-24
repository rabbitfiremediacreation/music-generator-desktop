import contextlib
import io
import json
import signal
import subprocess
import sys
import tempfile
import unittest
from importlib.util import find_spec
from pathlib import Path
from unittest import mock

import base
import cache
import checkpoint
import events
import files
import playlist
import prompts
import runner
import stop
from events import TrainingError
from request import Item, Options, load_request

OPTIONS = {
    "rank": 32, "alpha": 64, "steps": 400, "learning_rate": 1e-4, "batch_size": 1, "seed": 42, "checkpoint_every": 100,
}
HAS_RUNTIME = find_spec("torch") is not None and find_spec("acestep") is not None


class FolderTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.audio = self.folder / "song.wav"
        self.audio.write_bytes(b"audio")

    def write_request(self, item=None, options=None, **fields):
        request = {
            "base": "base", "work": "work", "output": "output",
            "items": [{"audio": str(self.audio), "caption": "calm piano", **(item or {})}],
            "options": OPTIONS | (options or {}), **fields,
        }
        path = self.folder / "request.json"
        path.write_text(json.dumps(request), encoding="utf-8")
        return path

    def assert_code(self, code, call, *arguments):
        with self.assertRaises(TrainingError) as caught:
            call(*arguments)
        self.assertEqual(caught.exception.code, code)


class RequestTest(FolderTest):
    def test_missing_lyrics_mean_an_instrumental(self):
        request = load_request(self.write_request({"lyrics": "", "bpm": None}, trigger=" zqblip "))
        self.assertEqual(request.items[0], Item(self.audio, "calm piano"))
        self.assertEqual(request.items[0].lyrics, "[Instrumental]")
        self.assertEqual(request.trigger, "zqblip")

    def test_rejects_values_the_trainer_or_the_adapter_loader_cannot_use(self):
        for item, options in (
            ({"caption": " "}, {}), ({"bpm": "fast"}, {}), ({"genre": "jazz"}, {}),
            ({}, {"rank": 2048}), ({}, {"alpha": 0.5}), ({}, {"steps": 0}), ({}, {"learning_rate": 0}), ({}, {"epochs": 3}),
        ):
            with self.subTest(item=item, options=options):
                self.assert_code("invalid_request", load_request, self.write_request(item, options))

    def test_rejects_an_empty_dataset_and_broken_files(self):
        self.assert_code("invalid_request", load_request, self.write_request(items=[]))
        self.assert_code("invalid_request", load_request, self.folder / "absent.json")


class CacheKeyTest(FolderTest):
    def test_only_a_changed_song_gets_a_new_key(self):
        other = self.folder / "other.wav"
        other.write_bytes(b"other")
        before = [cache.key(Item(path, "piano"), "") for path in (self.audio, other)]
        corrected = [cache.key(Item(self.audio, "organ"), ""), cache.key(Item(other, "piano"), "")]
        self.assertNotEqual(before[0], corrected[0])
        self.assertEqual(before[1], corrected[1])

    def test_covers_audio_lyrics_and_trigger_but_not_the_file_name(self):
        item = Item(self.audio, "piano")
        key = cache.key(item, "")
        self.assertNotEqual(key, cache.key(Item(self.audio, "piano", "la la"), ""))
        self.assertNotEqual(key, cache.key(item, "zqblip"))
        self.assertEqual(key, cache.key(Item(self.audio.rename(self.folder / "renamed.wav"), "piano"), ""))


class AtomicWriteTest(FolderTest):
    def test_keeps_the_previous_file_when_writing_fails(self):
        target = self.folder / "state"
        target.write_text("old")
        with self.assertRaises(KeyboardInterrupt), files.replacing(target) as temporary:
            temporary.write_text("half")
            raise KeyboardInterrupt
        self.assertEqual(target.read_text(), "old")
        self.assertFalse(target.with_name("state.part").exists())


class PlaylistTest(unittest.TestCase):
    def test_every_pass_plays_each_song_once_in_a_new_reproducible_order(self):
        songs = [playlist.song(position, 10, 42) for position in range(20)]
        self.assertEqual(sorted(songs[:10]), list(range(10)))
        self.assertEqual(sorted(songs[10:]), list(range(10)))
        self.assertNotEqual(songs[:10], songs[10:])
        self.assertEqual(songs, [playlist.song(position, 10, 42) for position in range(20)])


class BaseTest(FolderTest):
    def test_accepts_only_the_pinned_release(self):
        pin = {"bytes": 5, "sha256": files.sha256(self.audio)}
        with mock.patch.dict(base.RELEASE, files={"song.wav": pin}):
            base.verify(self.folder)
            self.audio.write_bytes(b"other")
            self.assert_code("base_mismatch", base.verify, self.folder)
            self.audio.unlink()
            self.assert_code("base_missing", base.verify, self.folder)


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


class MainTest(FolderTest):
    def run_command(self, command):
        output = io.StringIO()
        with (
            mock.patch.dict(runner.COMMANDS, test=command), mock.patch.object(events, "claim_stdout"),
            mock.patch.object(events, "_stream", output), mock.patch.object(stop, "listen"),
            mock.patch.dict(runner.os.environ), contextlib.redirect_stderr(io.StringIO()),
        ):
            code = runner.main("test")
        return code, [json.loads(line) for line in output.getvalue().splitlines()]

    def test_reports_known_failures_with_their_code_and_song(self):
        failure = TrainingError("audio_unreadable", item=3)
        self.assertEqual(
            self.run_command(mock.Mock(side_effect=failure)),
            (1, [{"type": "error", "code": "audio_unreadable", "item": 3}]),
        )

    def test_tells_exhausted_memory_from_other_failures(self):
        for text, code in (("MPS backend out of memory", "out_of_memory"), ("broken", "training_failed")):
            _, reported = self.run_command(mock.Mock(side_effect=RuntimeError(text)))
            self.assertEqual(reported, [{"type": "error", "code": code}])

    def test_leaves_without_the_teardown_that_can_crash(self):
        script = "import atexit, os, runner; atexit.register(os.abort); runner.leave(0)"
        self.assertEqual(subprocess.run([sys.executable, "-c", script], cwd=Path(__file__).parent).returncode, 0)

    def test_a_stop_is_neither_a_result_nor_an_error(self):
        self.assertEqual(self.run_command(mock.Mock(side_effect=stop.Stopped)), (128 + signal.SIGTERM, []))


class StopTest(unittest.TestCase):
    def test_stops_when_the_app_closes_its_lifeline(self):
        self.addCleanup(stop._requested.clear)
        with mock.patch.object(stop, "_wait_for_pipe_closure"):
            stop.check()
            stop._watch_parent()
        self.assertRaises(stop.Stopped, stop.check)


@unittest.skipUnless(HAS_RUNTIME, "needs the training runtime")
class CheckpointTest(FolderTest):
    def test_resumes_only_the_same_run(self):
        options = Options(**OPTIONS)
        identity = checkpoint.fingerprint(["song"], options)
        self.assertIsNone(checkpoint.Checkpoint(self.folder, identity).load())
        checkpoint.Checkpoint(self.folder, identity).save({"step": 3})
        self.assertEqual(checkpoint.Checkpoint(self.folder, identity).load()["step"], 3)
        for keys, changed in ((["other"], options), (["song"], Options(**OPTIONS | {"rank": 16}))):
            other = checkpoint.Checkpoint(self.folder, checkpoint.fingerprint(keys, changed))
            self.assert_code("checkpoint_mismatch", other.load)


@unittest.skipUnless(HAS_RUNTIME, "needs the training runtime")
class AdapterTest(FolderTest):
    def test_exports_the_layout_and_base_the_app_expects(self):
        import torch
        from peft import LoraConfig, get_peft_model
        from safetensors.torch import load_file

        import adapter

        model = torch.nn.ModuleDict({"q_proj": torch.nn.Linear(4, 6)})
        model.forward = lambda value: model["q_proj"](value)
        decoder = get_peft_model(model, LoraConfig(r=2, lora_alpha=4, target_modules=["q_proj"]))
        weights, config = adapter.export(decoder, self.folder / "adapter")
        shapes = {name: tuple(tensor.shape) for name, tensor in load_file(weights).items()}
        prefix = "base_model.model.q_proj"
        self.assertEqual(shapes, {f"{prefix}.lora_A.weight": (2, 4), f"{prefix}.lora_B.weight": (6, 2)})
        written = json.loads(config.read_text())
        self.assertEqual(written["base_model_name_or_path"], "ACE-Music/acestep-v15-sft")
        self.assertEqual(written["revision"], base.RELEASE["revision"])
        self.assertEqual((written["r"], written["lora_alpha"], written["target_modules"]), (2, 4, ["q_proj"]))


@unittest.skipUnless(HAS_RUNTIME, "needs the training runtime")
class AudioTest(FolderTest):
    def test_reads_mono_as_48_khz_stereo(self):
        import numpy as np
        import soundfile

        from conditioning import read_audio

        soundfile.write(self.audio, np.zeros(44100, dtype=np.float32), 44100)
        self.assertEqual(tuple(read_audio(self.audio).shape), (2, 48000))
        soundfile.write(self.audio, np.zeros(100, dtype=np.float32), 44100)
        self.assert_code("audio_unreadable", read_audio, self.audio)
        self.audio.write_bytes(b"no audio")
        self.assert_code("audio_unreadable", read_audio, self.audio)


if __name__ == "__main__":
    unittest.main()

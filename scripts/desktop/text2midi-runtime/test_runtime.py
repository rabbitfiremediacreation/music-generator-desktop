import hashlib
import io
import os
from pathlib import Path
import pickle
import sys
from tempfile import TemporaryDirectory
import unittest
from types import SimpleNamespace
from unittest.mock import Mock

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "src-tauri/resources/text2midi"))

from convert_vocab import _VocabularyUnpickler, convert
from text2midi import (
    DEFAULT_MAX_TOKENS,
    DEFAULT_TEMPERATURE,
    MAX_TOKENS,
    VOCABULARY,
    load_vocabulary,
    parse_args,
)


class VocabularyTest(unittest.TestCase):
    def test_converted_file_hash(self):
        self.assertEqual(
            hashlib.sha256(VOCABULARY.read_bytes()).hexdigest(),
            "ba7c3f890496896bd22f67b9be11e645126791c45a8a5b59ff75c3cb3b941843",
        )

    def test_rejects_unpinned_source(self):
        with TemporaryDirectory() as temporary:
            wrong_file = Path(temporary) / "vocab_remi.pkl"
            wrong_file.write_bytes(b"\0" * 27_256)
            with self.assertRaisesRegex(ValueError, "pinned official"):
                convert(wrong_file)

    def test_rejects_unexpected_pickle_globals(self):
        with self.assertRaisesRegex(pickle.UnpicklingError, "Unexpected vocabulary global"):
            _VocabularyUnpickler(io.BytesIO(b"cbuiltins\neval\n.")).load()

    @unittest.skipUnless(os.getenv("TEXT2MIDI_TEST_PICKLE"), "requires the pinned upstream vocabulary")
    def test_conversion_reproduces_shipped_bytes(self):
        source = Path(os.environ["TEXT2MIDI_TEST_PICKLE"])
        self.assertEqual(convert(source).encode("utf-8"), VOCABULARY.read_bytes())

    def test_decodes_token_ids_to_independent_midi_reader(self):
        import mido

        tokenizer = load_vocabulary()
        sequence = [
            "Bar_None", "TimeSig_4/4", "Position_0", "Tempo_121.29",
            "Program_0", "Pitch_60", "Velocity_79", "Duration_1.0.4",
            "Program_32", "Pitch_48", "Velocity_79", "Duration_1.0.4",
        ]
        score = tokenizer.decode([tokenizer.vocab[token] for token in sequence])
        with TemporaryDirectory() as temporary:
            path = Path(temporary) / "composition.mid"
            score.dump_midi(path)
            midi = mido.MidiFile(path)
        tracks_with_notes = [
            [message.note for message in track if message.type == "note_on" and message.velocity > 0]
            for track in midi.tracks
        ]
        self.assertEqual([notes for notes in tracks_with_notes if notes], [[60], [48]])
        tempos = [message.tempo for track in midi.tracks for message in track if message.type == "set_tempo"]
        self.assertAlmostEqual(mido.tempo2bpm(tempos[0]), 121.29, places=2)


class RunnerArgumentsTest(unittest.TestCase):
    def _args(self, extra=()):
        return [
            "--model-dir", "/models",
            "--prompt", "Slow piano waltz in A minor",
            "--output", "/tmp/song.mid",
            "--seed", "133",
            *extra,
        ]

    def test_omitted_flags_keep_the_pinned_runner_defaults(self):
        args = parse_args(self._args())
        self.assertEqual(args.max_tokens, DEFAULT_MAX_TOKENS)
        self.assertEqual(args.temperature, DEFAULT_TEMPERATURE)

    def test_accepts_a_non_default_max_token_count(self):
        args = parse_args(self._args(("--max-tokens", "768")))
        self.assertEqual(args.max_tokens, 768)
        self.assertEqual(args.temperature, DEFAULT_TEMPERATURE)

    def test_accepts_a_non_default_temperature(self):
        args = parse_args(self._args(("--temperature", "0.7")))
        self.assertEqual(args.temperature, 0.7)

    def test_rejects_token_and_temperature_bounds(self):
        for extra in (
            ("--max-tokens", "0"),
            ("--max-tokens", str(MAX_TOKENS + 1)),
            ("--temperature", "-0.1"),
            ("--temperature", "2.01"),
        ):
            with self.assertRaises(SystemExit):
                parse_args(self._args(extra))

    def test_rejects_a_combined_prompt_above_the_encoder_limit(self):
        from text2midi import encode_prompt

        tokenizer = Mock(return_value={"input_ids": SimpleNamespace(shape=(1, 513))})
        with self.assertRaisesRegex(ValueError, "512.*tokens"):
            encode_prompt(tokenizer, "Slowly building piano. Jazz, cello.")
        tokenizer.assert_called_once_with("Slowly building piano. Jazz, cello.", return_tensors="pt", truncation=False)


if __name__ == "__main__":
    unittest.main()

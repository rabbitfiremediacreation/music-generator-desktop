"""Count tokens as the Python runners do, as a reference for src-tauri/src/text_budget/tokens.rs.

Usage: token-counts.py T5_FOLDER XLM_ROBERTA_FOLDER > src-tauri/tests/fixtures/token-counts.json
Each folder holds the config and tokenizer files of an installed model. No weights are read.
"""

import json
from pathlib import Path
import sys
from types import SimpleNamespace

from transformers import AutoTokenizer

sys.path.insert(0, str(Path(__file__).parent / "mimetic-runtime"))
from generate_clip import conditioned_prompt  # noqa: E402

MIMETIC_LIMIT = 128
SAMPLES = (
    "Warm jazz",
    "  Warm   jazz,\n\n brushed\tdrums  ",
    "Schöne Grüße, süßer Käse für Übermütige",
    "e\u0301te\u0301 cafe\u0301 – déjà vu",
    "🎹🎸 lo-fi 👨\u200d👩\u200d👧 beats 🏳️\u200d🌈",
    "静かなピアノと雨の音",
    "温暖的爵士乐，柔和的鼓",
    "따뜻한 재즈",
    "Тёплый джаз с роялем",
    "[Verse] <pad> </s> <s> <mask> <extra_id_0> 128-bit",
    "\u3000full\u00a0width\u3000 ＡＢＣ ①②③ ﬁne\u200bprint\ufeff",
    "x" * 300,
    "ノ" * 300,
)
PIECES = ("warm jazz, ", "Grüße ", "🎹 ", "音楽 ", "e\u0301te\u0301 ", "a   b\n")


def tokens(tokenizer, text):
    return len(tokenizer(text, verbose=False)["input_ids"])


def around(limit, count):
    """Texts of every kind with exactly `limit` tokens and with one more."""
    for piece in PIECES:
        text = piece
        while count(text + piece) <= limit - 2:
            text += piece
        while count(text) < limit:
            text = text.rstrip() + " the"
        assert count(text) == limit, (piece, count(text))
        yield from (text, text + " the")


def mimetic(tokenizer):
    conditioner = SimpleNamespace(tokenizer=tokenizer, max_length=MIMETIC_LIMIT)
    meters = ((120, 4), (93, 1))
    for bpm, bars in meters:
        meter = f"{bpm} BPM, {bars} {'bar' if bars == 1 else 'bars'}"

        def wordings(text):
            return [tokens(tokenizer, value) for value in (f"{text.strip()}, {meter}", f"{meter}, {text.strip()}")]

        for text in (*SAMPLES, *around(MIMETIC_LIMIT, lambda value: min(wordings(value)))):
            try:
                conditioned_prompt(SimpleNamespace(prompt=text, bpm=bpm, bars=bars), conditioner)
                fits = True
            except ValueError:
                fits = False
            yield {"text": text, "bpm": bpm, "bars": bars, "tokens": min(wordings(text)), "fits": fits,
                   "negative": tokens(tokenizer, text.strip())}


def diffrhythm(tokenizer):
    limit = tokenizer.model_max_length
    for text in (*SAMPLES, *around(limit, lambda value: tokens(tokenizer, value))):
        count = len(tokenizer.encode(text.strip(), verbose=False))
        yield {"text": text, "tokens": count, "fits": count <= limit}


if __name__ == "__main__":
    t5, xlm_roberta = map(AutoTokenizer.from_pretrained, sys.argv[1:3])
    json.dump({"mimetic-a0": list(mimetic(t5)), "diffrhythm2": list(diffrhythm(xlm_roberta))}, sys.stdout, ensure_ascii=False, indent=1)

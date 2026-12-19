"""Record how PyYAML writes a description into a plan, for the test in `src/yaml.rs`.

Run with the interpreter of an installed ACE Music 0.3.2 runtime:
    python -I tests/captions.py > tests/captions.json
"""
import json
import sys

import yaml

LONG = "A warm indie pop song with a close female voice, brushed drums and a round upright bass"
STARTS = [
    "-", "- soft piano", "-soft piano", "? who knows", "?", ":", ": a", "# one", "[Verse] soft", "{a} b", "&a", "*a", "!a",
    "|a", ">a", "'a' b", '"a" b', "%a", "@a", "`a", "--- a", "... a", "a ... b", ",a",
]
INSIDE = [
    "jazz: warm", "jazz:warm", "jazz:", "jazz #1", "jazz#1", "90 BPM, A minor", "it's warm", "warm, soft [live]", "a 'b' c",
    "Grüße aus Köln", "夜の港 静かな歌", "soft 🎹 piano", "café — slow", "a \\ b", "a | b", "x = y",
]
OTHER = [
    "yes", "No", "ON", "true", "~", "null", "=", "<<", "123", "-5", "+1_000", "0x1F", "0b101", "017", "1:30", "1.5", ".5", "1.5e+3",
    "1:30.5", ".inf", "-.INF", ".nan", "2026-12-19", "2026-12-19 10:00:00", "2026-1-2T3:04:05.6 +01:00", "90 bpm", "yes please", "1.5x",
]
WRAPPED = [
    LONG, f"{LONG}. {LONG}. {LONG}", f"it's: {LONG}, it's {LONG}", " ".join(["ä"] * 200), "x" * 120, f"{'x' * 120} y z",
    f"don't: {'x' * 71} 'y' z", *(f"{'x' * length} yy zz" for length in range(68, 76)), *(f": {'x' * length} 'y' zz" for length in range(66, 74)),
]
cases = []
for text in STARTS + INSIDE + OTHER + WRAPPED:
    text = " ".join(text.split())
    written = yaml.safe_dump({"caption": text}, allow_unicode=True, sort_keys=False)
    cases.append((text, written.rstrip("\n")))
json.dump(cases, sys.stdout, indent=0, ensure_ascii=False)

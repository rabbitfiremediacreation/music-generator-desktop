"""Record how the official runtime transposes scores, for the test in `src/transpose.rs`.

    python3 -I tests/transpose.py <acemusic>/cover/transpose.py > tests/transpose.json

The scores are made up here; none comes from a model or a song.
"""
import importlib.util
import json
import sys

spec = importlib.util.spec_from_file_location("transpose", sys.argv[1])
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

SCORES = [
    "X:1\nM:4/4\nL:1/8\nK:C\nCDEF GABc | c'2 B,2 A,,2 z2 | \"C\"E2 \"G/B\"D2 \"Am7\"C4 |]\n",
    "X:1\nK:Dm\nV:1 name=\"Vocal\"\nV:2\nV:1\n\"Dm\"D2 F2 A2 d2 | ^c2 =c2 _B2 A2 | % a comment with C and D\nV:2\n[D,F,A,]4 [K:F] \"Bb\"B,4 | \"^annotation\" F4 !fermata! c4 |\n",
    "K:F#\n^^F2 G2 | __B2 =e'2 | \"F#m7/C#\"f4 +trill+ g4 |\n",
    "K:Bb mix\nB,2 _A2 | \"Eb\"e2 \"F7\"f2 | \"N.C.\" z4 |\n",
    "K:none\nC2 ^C2 D2 _E2 | \"C\"c4 |\n",
    "X:2\nT:Title\nK:Ab major clef=bass\nA,2 B,2 C2 _D2 | [K:C#m] ^B2 c2 | \"Ab/C\"e4 |]\n",
    "K:E dor\nE2 ^F2 G2 A2 | B2 ^c2 d2 e2 | \"Em\"e8 |\n|: \"A\"A2 c2 :|\n",
]
cases = [(score, semitones, module.transpose(score, semitones))
         for score in SCORES for semitones in (-12, -7, -5, -2, -1, 1, 3, 6, 11, 12)]
json.dump(cases, sys.stdout, indent=0, ensure_ascii=False)

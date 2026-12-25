"""Write a small synthetic dataset for a reproducible trial run.

Every clip shares one sound: a fast pulse-wave arpeggio over a triangle bass with noise hats. The
captions never describe that sound, so only the trigger word can call it up afterwards.
"""

import json
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

RATE = 44100
SECONDS = 12
CLIPS = 24
HELD_OUT = 4
TRIGGER = "zorblax"
MOODS = ("bright", "dark", "playful", "calm", "driving", "dreamy")
SCALES = {"major": (0, 4, 7, 11), "minor": (0, 3, 7, 10)}
ROOTS = ("C", "D", "E", "F", "G", "A")
SEMITONES = (0, 2, 4, 5, 7, 9)
PROGRESSION = (0, 5, 3, 7)


def pulse(frequency, time, width):
    return np.where((frequency * time) % 1 < width, 1.0, -1.0)


def triangle(frequency, time):
    return 4 * np.abs((frequency * time) % 1 - 0.5) - 1


def render(root, scale, bpm, rng):
    """Play sixteenth-note arpeggios, one chord per bar."""
    note = 15 / bpm
    time = np.arange(SECONDS * RATE) / RATE
    index = (time / note).astype(int)
    phase = (time % note) / note
    chord = np.take(PROGRESSION, index // 16 % len(PROGRESSION))
    tone = np.take(SCALES[scale], rng.permutation(4)[index % 4]) + 12 * (index // 4 % 2)
    lead = pulse(261.63 * 2 ** ((root + chord + tone) / 12), time, rng.choice((0.125, 0.25))) * np.exp(-3 * phase)
    bass = triangle(65.41 * 2 ** ((root + chord) / 12), time)
    hats = rng.uniform(-1, 1, len(time)) * np.exp(-18 * phase) * (index % 2)
    left, right = lead * (0.7 + 0.3 * np.sin(2 * np.pi * time)), lead * (0.7 - 0.3 * np.sin(2 * np.pi * time))
    return np.stack([left, right], axis=1) * 0.22 + (bass * 0.3 + hats * 0.12)[:, None]


def clip(number, folder):
    rng = np.random.default_rng(number)
    root, scale = int(rng.integers(len(ROOTS))), str(rng.choice(list(SCALES)))
    bpm = int(rng.integers(90, 151))
    path = folder / f"clip-{number:02}.wav"
    sf.write(path, render(SEMITONES[root], scale, bpm, rng), RATE, subtype="PCM_16")
    caption = f"a {MOODS[number % len(MOODS)]} melody"
    return {"audio": str(path), "caption": caption, "bpm": bpm, "key": f"{ROOTS[root]} {scale}"}


def main(folder, base):
    folder = Path(folder).resolve()
    training, held_out = folder / "clips", folder / "held-out"
    for path in (training, held_out):
        path.mkdir(parents=True, exist_ok=True)
    items = [clip(number, training if number < CLIPS - HELD_OUT else held_out) for number in range(CLIPS)]
    request = {
        "base": str(Path(base).resolve()), "items": items[: CLIPS - HELD_OUT], "trigger": TRIGGER,
        "work": str(folder / "work"), "output": str(folder / "adapter"),
        "options": {
            "rank": 16, "alpha": 16, "steps": 500, "learning_rate": 1e-4,
            "batch_size": 1, "seed": 42, "checkpoint_every": 100,
        },
    }
    (folder / "request.json").write_text(json.dumps(request, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main(*sys.argv[1:])

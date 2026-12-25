"""Synthesize a small, rights-free dataset with one unmistakable sound for trying out the trainer.

Every clip plays a pentatonic melody on a hard-panned square wave with a crushed noise beat. The
captions never mention that sound, so that only the trigger word can stand for it.
"""

import json
import sys
from pathlib import Path

import numpy as np
import soundfile

RATE = 44100
SECONDS = 20
TRIGGER = "zqblip"
HELD_OUT = 2
SCALE = (0, 3, 5, 7, 10, 12, 15, 17)
KEYS = ("A minor", "C minor", "D minor", "E minor", "F minor", "G minor", "B minor")
ROOTS = (57, 60, 62, 52, 53, 55, 59)
MOODS = ("cheerful", "calm", "driving", "playful", "dreamy", "tense", "sunny")


def note(pitch, length):
    time = np.arange(length) / RATE
    wave = np.sign(np.sin(2 * np.pi * 440 * 2 ** ((pitch - 69) / 12) * time))
    return wave * np.exp(-4 * time) * 0.3


def beat(length, rng):
    """Noise held over eight samples, which gives it a coarse, crushed sound."""
    noise = np.repeat(rng.uniform(-1, 1, length // 8 + 1), 8)[:length]
    return noise * np.exp(-60 * np.arange(length) / RATE) * 0.25


def clip(root, bpm, rng):
    step = int(RATE * 60 / bpm / 2)
    audio = np.zeros((RATE * SECONDS, 2), dtype=np.float32)
    melody = rng.choice(SCALE, 8)
    for index, start in enumerate(range(0, len(audio) - step, step)):
        audio[start:start + step, index % 2] += note(root + 12 + melody[index % 8], step)
        if index % 4 == 0:
            audio[start:start + step] += note(root - 12, step)[:, None]
        if index % 2:
            audio[start:start + step] += beat(step, rng)[:, None]
    return audio


def write(folder, count=14):
    folder.mkdir(parents=True, exist_ok=True)
    rng = np.random.default_rng(7)
    items = []
    for index in range(count):
        bpm, choice = 90 + 5 * index, index % len(KEYS)
        path = folder / f"clip-{index + 1:02}.flac"
        soundfile.write(path, clip(ROOTS[choice], bpm, rng), RATE)
        items.append({"audio": str(path), "caption": f"a {MOODS[choice]} instrumental melody with a steady beat",
                      "bpm": bpm, "key": KEYS[choice]})
    dataset = {"trigger": TRIGGER, "items": items[:-HELD_OUT], "held_out": items[-HELD_OUT:]}
    (folder / "dataset.json").write_text(json.dumps(dataset, indent=2), encoding="utf-8")


if __name__ == "__main__":
    write(Path(sys.argv[1]).resolve())

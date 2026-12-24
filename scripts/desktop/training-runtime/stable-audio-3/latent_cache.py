"""Latents and prompts of the clips, one entry per audio content and text."""

import hashlib
import json

import files
import upstream
from events import TrainingError, report

CODEC = "same-s"
MAX_SECONDS = 600


def entry_key(audio_digest, text):
    return hashlib.sha256(f"{audio_digest}\n{text}".encode()).hexdigest()


def keys(items):
    """Identify every clip by its content, so a corrected caption only replaces its own entry."""
    result = {}
    for number, item in enumerate(items, 1):
        try:
            result[entry_key(files.digest(item.audio), item.text)] = item
        except OSError as error:
            raise TrainingError("audio_missing") from error
        report("progress", phase="prepare", completed=number, total=len(items))
    return result


def fill(folder, entries, encode):
    """Keep exactly the given entries. encode(item) returns latents and trainer metadata."""
    folder.mkdir(parents=True, exist_ok=True)
    for file in folder.iterdir():
        if file.stem not in entries:
            file.unlink()
    for number, (key, item) in enumerate(entries.items(), 1):
        if not (folder / f"{key}.json").is_file():
            write_entry(folder, key, *encode(item))
        report("progress", phase="cache", completed=number, total=len(entries))


def write_entry(folder, key, latents, metadata):
    """The trainer only reads latents with metadata, so the metadata completes the entry."""
    import numpy as np

    np.save(folder / f"{key}.npy", latents)
    files.replace(folder / f"{key}.json", lambda path: path.write_text(json.dumps(metadata), encoding="utf-8"))


def longest(folder):
    """Return the length of the longest cached clip in latent frames."""
    return max(json.loads(path.read_text(encoding="utf-8"))["latent_shape"][1] for path in folder.glob("*.json"))


class Encoder:
    """The official pre-encoder, loaded with the first clip that is not cached yet."""

    def __init__(self):
        self._model = None

    def __call__(self, item):
        pre_encode = upstream.module("pre_encode_mlx")
        if self._model is None:
            self._model = pre_encode.load_codec_encoder(CODEC)
        model, pad_modulo = self._model
        try:
            audio = pre_encode.load_audio(item.audio)[:, : pre_encode.max_samples_for_duration(MAX_SECONDS)]
            if not audio.size:
                raise ValueError("The clip is empty")
        except (RuntimeError, ValueError) as error:
            raise TrainingError("audio_unreadable") from error
        latents, mask, seconds = pre_encode.encode_file(model, audio, pad_modulo=pad_modulo)
        return latents, {
            "prompt": item.text, "seconds_total": seconds, "seconds_start": 0,
            "audio_samples": audio.shape[1], "latent_shape": list(latents.shape), "padding_mask": mask,
        }

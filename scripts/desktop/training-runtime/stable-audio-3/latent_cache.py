"""Latents and prompts of the clips in the layout the trainer reads."""

import json

import upstream
from common import audio, files
from prompts import prompt

CODEC = "same-s"


class Cache:
    """Holds exactly the given entries, because the trainer uses every file of the folder."""

    def __init__(self, folder, keys):
        self.folder = folder
        folder.mkdir(parents=True, exist_ok=True)
        for file in folder.iterdir():
            if file.stem not in keys:
                file.unlink()

    def _metadata(self, key):
        return self.folder / f"{key}.json"

    def __contains__(self, key):
        return self._metadata(key).is_file()

    def store(self, key, entry):
        """The trainer only reads latents with metadata, so the metadata completes the entry."""
        import numpy as np

        latents, metadata = entry
        np.save(self.folder / f"{key}.npy", latents)
        with files.replacing(self._metadata(key)) as temporary:
            temporary.write_text(json.dumps(metadata), encoding="utf-8")

    def longest(self):
        """Return the length of the longest clip in latent frames."""
        return max(
            json.loads(path.read_text(encoding="utf-8"))["latent_shape"][1] for path in self.folder.glob("*.json")
        )


class Encoder:
    """The official pre-encoder."""

    def __init__(self, trigger):
        self._trigger = trigger
        self._upstream = upstream.module("pre_encode_mlx")
        self._model, self._pad_modulo = self._upstream.load_codec_encoder(CODEC)

    def __call__(self, item):
        samples = audio.decode(self._upstream.load_audio, item.audio)
        audio.check(samples, samples.shape[1] / self._upstream.SAMPLE_RATE)
        latents, mask, seconds = self._upstream.encode_file(self._model, samples, pad_modulo=self._pad_modulo)
        return latents, {
            "prompt": prompt(item, self._trigger), "seconds_total": seconds, "seconds_start": 0,
            "audio_samples": samples.shape[1], "latent_shape": list(latents.shape), "padding_mask": mask,
        }

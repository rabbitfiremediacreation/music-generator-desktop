"""Prepared songs, stored under a key of everything that shapes them."""

from common import files

VERSION = 1


def describe(item, trigger):
    """Everything but the audio and the base that shapes a prepared song."""
    return [VERSION, item.caption, item.lyrics, item.language, item.bpm, item.key, trigger]


class Cache:
    def __init__(self, folder):
        self.folder = folder

    def _path(self, key):
        return self.folder / f"{key}.safetensors"

    def __contains__(self, key):
        return self._path(key).is_file()

    def store(self, key, tensors):
        from safetensors.torch import save_file

        with files.replacing(self._path(key)) as temporary:
            save_file(tensors, temporary)

    def load(self, key):
        from safetensors.torch import load_file

        return load_file(self._path(key))

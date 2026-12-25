"""The preparation every trainer shares: identify the songs, then encode the ones that are not cached."""

import hashlib
import json

from common import base, files
from common.events import TrainingError, progress


def identify(request, release, describe):
    """Verify the base and return the cache key of every song.

    describe(item) returns everything but the audio that shapes the cached entry. A corrected
    caption therefore changes only the key of its own song.
    """
    total = len(request.items)
    progress("prepare", 0, total)
    base.verify(release, request.base)
    keys = []
    for index, item in enumerate(request.items):
        try:
            audio = files.sha256(item.audio)
        except OSError as error:
            raise TrainingError("audio_unreadable", index) from error
        identity = [release["revision"], audio, describe(item)]
        keys.append(hashlib.sha256(json.dumps(identity).encode()).hexdigest())
        progress("prepare", index + 1, total)
    return keys


def fill(cache, items, keys, load_encoder):
    """Encode the missing songs. The encoder is loaded only if there are any."""
    total = len(keys)
    missing = [index for index, key in enumerate(keys) if key not in cache]
    progress("cache", total - len(missing), total)
    if not missing:
        return
    encode = load_encoder()
    for done, index in enumerate(missing, total - len(missing) + 1):
        try:
            cache.store(keys[index], encode(items[index]))
        except TrainingError as error:
            raise TrainingError(error.code, index) from error
        progress("cache", done, total)

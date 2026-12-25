"""The recordings every trainer accepts."""

from common.events import TrainingError

MAX_SECONDS = 600


def decode(read, path):
    """Return read(path), a function of the trainer. libsndfile reports a broken file as RuntimeError."""
    try:
        return read(path)
    except (OSError, RuntimeError, ValueError) as error:
        raise TrainingError("audio_unreadable") from error


def check(samples, seconds):
    """Refuse decoded audio that is too short, too long or not finite."""
    import numpy as np

    if seconds < 1 or not np.isfinite(samples).all():
        raise TrainingError("audio_unreadable")
    if seconds > MAX_SECONDS:
        raise TrainingError("audio_too_long")

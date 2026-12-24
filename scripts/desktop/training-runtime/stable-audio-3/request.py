"""The training request the app writes as a JSON file."""

import json
import math
from dataclasses import dataclass
from pathlib import Path

from events import TrainingError

MAX_RANK = 512
MAX_ALPHA = 4096


@dataclass(frozen=True)
class Item:
    audio: Path
    text: str


@dataclass(frozen=True)
class Options:
    rank: int
    alpha: float
    steps: int
    learning_rate: float
    batch_size: int
    seed: int
    checkpoint_every: int

    def __post_init__(self):
        counts = (self.rank, self.steps, self.batch_size, self.checkpoint_every)
        if any(type(count) is not int or count < 1 for count in counts) or self.rank > MAX_RANK:
            raise ValueError("Counts must be positive integers within the supported range")
        if type(self.seed) is not int or self.seed < 0:
            raise ValueError("The seed must be a nonnegative integer")
        if not 0 < self.alpha <= MAX_ALPHA or not 0 < self.learning_rate < math.inf:
            raise ValueError("Alpha and learning rate must be positive and finite")


@dataclass(frozen=True)
class Request:
    base: Path
    items: tuple[Item, ...]
    work: Path
    output: Path
    options: Options


def training_text(item, trigger=None):
    """Describe a clip in the form the app sends to the model when it generates music.

    The prefix and the replaced pipe match `stable_audio_text` in model_conditioning.rs. Lyrics and
    language are left out because the model is instrumental.
    """
    caption = item["caption"].strip()
    if not caption:
        raise ValueError("Every clip needs a caption")
    parts = [trigger, caption, item.get("bpm") and f"{item['bpm']:g} BPM", item.get("key")]
    description = ", ".join(part for part in parts if part).replace("|", ",")
    return f"TrackType: Music, VocalType: Instrumental, {description}"


def load(path):
    try:
        data = json.loads(Path(path).read_text(encoding="utf-8"))
        items = tuple(
            Item(Path(item["audio"]), training_text(item, data.get("trigger"))) for item in data["items"]
        )
        if not items:
            raise ValueError("The dataset is empty")
        return Request(
            Path(data["base"]), items, Path(data["work"]), Path(data["output"]), Options(**data["options"]),
        )
    except (AttributeError, KeyError, TypeError, ValueError) as error:
        raise TrainingError("invalid_request") from error

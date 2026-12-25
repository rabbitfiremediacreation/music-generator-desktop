"""The training request of the app, checked before any model is loaded."""

import json
from dataclasses import dataclass
from pathlib import Path

from common.events import TrainingError

INSTRUMENTAL = "[Instrumental]"


def require(condition):
    if not condition:
        raise TrainingError("invalid_request")


def _text(value):
    return isinstance(value, str) and bool(value.strip())


def _integer(value, first, last):
    return type(value) is int and first <= value <= last


@dataclass(frozen=True)
class Item:
    audio: Path
    caption: str
    lyrics: str = INSTRUMENTAL
    language: str = "unknown"
    bpm: int | None = None
    key: str | None = None

    @classmethod
    def parse(cls, fields):
        given = {name: value for name, value in fields.items() if value not in (None, "")}
        item = cls(**given)
        require(all(map(_text, (item.audio, item.caption, item.lyrics, item.language))))
        require(item.bpm is None or _integer(item.bpm, 1, 999))
        require(item.key is None or _text(item.key))
        return cls(**{**given, "audio": Path(item.audio)})


@dataclass(frozen=True)
class Options:
    """Rank and alpha stay within the limits of all adapter loaders of the app."""

    rank: int
    alpha: int
    steps: int
    learning_rate: float
    batch_size: int
    seed: int
    checkpoint_every: int

    def __post_init__(self):
        require(_integer(self.rank, 1, 512))
        require(_integer(self.alpha, 1, 4096))
        require(_integer(self.steps, 1, 1_000_000))
        require(isinstance(self.learning_rate, (int, float)) and 0 < self.learning_rate < 1)
        require(_integer(self.batch_size, 1, 64))
        require(_integer(self.seed, 0, 2**32 - 1))
        require(_integer(self.checkpoint_every, 1, 1_000_000))


@dataclass(frozen=True)
class Request:
    base: Path
    items: tuple[Item, ...]
    work: Path
    output: Path
    options: Options
    trigger: str = ""

    @classmethod
    def parse(cls, fields):
        folders = {name: Path(fields[name]).absolute() for name in ("base", "work", "output")}
        items = tuple(map(Item.parse, fields["items"]))
        trigger = fields.get("trigger") or ""
        require(items and isinstance(trigger, str))
        return cls(**folders, items=items, options=Options(**fields["options"]), trigger=trigger.strip())


def load_request(path):
    try:
        return Request.parse(json.loads(Path(path).read_text(encoding="utf-8")))
    except (OSError, ValueError, TypeError, KeyError, AttributeError) as error:
        raise TrainingError("invalid_request") from error

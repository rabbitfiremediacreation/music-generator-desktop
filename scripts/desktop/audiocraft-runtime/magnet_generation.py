"""MAGNeT Small 30s sampling contract for the pinned AudioCraft 1.3.0 runner.

GitHub #286 / #258. Shared AudioCraft CLI wiring is owned by #285; this module is
the MAGNeT-only settings, defaults, validation and set_generation_params boundary.
"""

from __future__ import annotations

import argparse
from typing import Any, Mapping, MutableMapping, Sequence

PROFILE = "magnet-small-30secs"
AUDIOCRAFT_VERSION = "1.3.0"
AUDIOCRAFT_REVISION = "72cb16f9fb239e9cf03f7bd997198c7d7a67a01c"
DESKTOP_RUNTIME = "72cb16f9fb239e9cf03f7bd997198c7d7a67a01c+desktop.1"
CHECKPOINT_REVISION = "7d62a3ef839d51abb5f087ac72732d6f45301460"
PRECISION = "PyTorch"
DEVICE = "cpu"

DURATION_SECONDS = 30.0
CODEBOOK_STAGES = 4
SAMPLE_RATE = 32_000
CODEC_FRAME_RATE = 50
MAX_SEED = 0xFFFFFFFF
MAX_STAGE_STEPS = 200
MAX_TEMPERATURE = 20.0
MAX_CFG = 50.0
SPAN_ARRANGEMENTS = ("nonoverlap", "stride1")

# Public MAGNeT.set_generation_params names. The model stores temperature as "temp".
API_DEFAULTS = {
    "use_sampling": True,
    "top_k": 0,
    "top_p": 0.9,
    "temperature": 3.0,
    "max_cfg_coef": 10.0,
    "min_cfg_coef": 1.0,
    "decoding_steps": [20, 10, 10, 10],
    "span_arrangement": "nonoverlap",
}

# Demo / paper 30-second music recommendation. Not applied unless the job asks.
RECOMMENDED_30S = {
    **API_DEFAULTS,
    "decoding_steps": [60, 10, 10, 10],
    "span_arrangement": "stride1",
}

NON_DEFAULT_REGRESSION = {
    "use_sampling": True,
    "top_k": 0,
    "top_p": 0.9,
    "temperature": 1.5,
    "max_cfg_coef": 10.0,
    "min_cfg_coef": 1.0,
    "decoding_steps": [60, 10, 10, 10],
    "span_arrangement": "stride1",
}

GENERATION_KEYS = tuple(API_DEFAULTS)


class MagnetError(ValueError):
    """Invalid MAGNeT Small 30s generation options."""


def _finite(value: Any) -> bool:
    return isinstance(value, (int, float)) and value == value and abs(value) != float("inf")


def decoding_steps(value: Any) -> list[int]:
    if isinstance(value, str):
        parts = [part.strip() for part in value.split(",") if part.strip()]
        value = parts
    if not isinstance(value, Sequence) or isinstance(value, (str, bytes)):
        raise MagnetError("magnet_invalid_decoding_steps")
    steps = []
    for item in value:
        if isinstance(item, bool):
            raise MagnetError("magnet_invalid_decoding_steps")
        if isinstance(item, str):
            item = item.strip()
        try:
            stage = int(item)
        except (TypeError, ValueError):
            raise MagnetError("magnet_invalid_decoding_steps") from None
        if isinstance(item, float) and item != stage:
            raise MagnetError("magnet_invalid_decoding_steps")
        if not 1 <= stage <= MAX_STAGE_STEPS:
            raise MagnetError("magnet_invalid_decoding_steps")
        steps.append(stage)
    if len(steps) != CODEBOOK_STAGES:
        raise MagnetError("magnet_invalid_decoding_steps")
    return steps


def requested(values: Mapping[str, Any] | None = None) -> dict[str, Any]:
    """Read nested params.magnet plus a legacy flat overlay."""
    source = dict(values or ())
    nested = source.get("magnet")
    if isinstance(nested, Mapping):
        source = {**source, **dict(nested)}
    out = {}
    for key in GENERATION_KEYS:
        if key in source and source[key] is not None:
            out[key] = source[key]
    return out


def effective(values: Mapping[str, Any] | None = None) -> dict[str, Any]:
    """Omitted fields keep the AudioCraft 1.3.0 MAGNeT.__init__ defaults."""
    source = requested(values)
    resolved = dict(API_DEFAULTS)
    if "decoding_steps" in source:
        resolved["decoding_steps"] = decoding_steps(source["decoding_steps"])
    for key in ("use_sampling", "top_k", "top_p", "temperature", "max_cfg_coef", "min_cfg_coef", "span_arrangement"):
        if key in source:
            resolved[key] = source[key]
    validate(resolved)
    resolved["decoding_steps"] = list(resolved["decoding_steps"])
    return resolved


def validate(values: Mapping[str, Any]) -> dict[str, Any]:
    source = dict(values)
    if "use_sampling" in source and not isinstance(source["use_sampling"], bool):
        raise MagnetError("magnet_invalid_use_sampling")
    if "top_k" in source:
        top_k = source["top_k"]
        if isinstance(top_k, bool) or not isinstance(top_k, int) or top_k < 0:
            raise MagnetError("magnet_invalid_top_k")
    if "top_p" in source:
        top_p = source["top_p"]
        if not _finite(top_p) or not 0.0 <= float(top_p) <= 1.0:
            raise MagnetError("magnet_invalid_top_p")
    if "temperature" in source:
        temperature = source["temperature"]
        if not _finite(temperature) or not 0.0 <= float(temperature) <= MAX_TEMPERATURE:
            raise MagnetError("magnet_invalid_temperature")
    if "max_cfg_coef" in source:
        max_cfg = source["max_cfg_coef"]
        if not _finite(max_cfg) or not 0.0 <= float(max_cfg) <= MAX_CFG:
            raise MagnetError("magnet_invalid_max_cfg_coef")
    if "min_cfg_coef" in source:
        min_cfg = source["min_cfg_coef"]
        if not _finite(min_cfg) or not 0.0 <= float(min_cfg) <= MAX_CFG:
            raise MagnetError("magnet_invalid_min_cfg_coef")
    if {"min_cfg_coef", "max_cfg_coef"} <= source.keys():
        if float(source["min_cfg_coef"]) > float(source["max_cfg_coef"]):
            raise MagnetError("magnet_invalid_cfg_anneal")
    if "span_arrangement" in source and source["span_arrangement"] not in SPAN_ARRANGEMENTS:
        raise MagnetError("magnet_invalid_span_arrangement")
    if "decoding_steps" in source:
        source["decoding_steps"] = decoding_steps(source["decoding_steps"])
    return source


def validate_job(params: Mapping[str, Any]) -> dict[str, Any]:
    duration = params.get("duration")
    if not _finite(duration) or float(duration) != DURATION_SECONDS:
        raise MagnetError("magnet_invalid_duration")
    seed = params.get("seed")
    if isinstance(seed, bool) or not isinstance(seed, int) or not 0 <= seed <= MAX_SEED:
        raise MagnetError("magnet_invalid_seed")
    return effective(params)


def generation_kwargs(values: Mapping[str, Any] | None = None) -> dict[str, Any]:
    """Keyword arguments for MAGNeT.set_generation_params (public API names)."""
    params = effective(values)
    return {
        "use_sampling": bool(params["use_sampling"]),
        "top_k": int(params["top_k"]),
        "top_p": float(params["top_p"]),
        "temperature": float(params["temperature"]),
        "max_cfg_coef": float(params["max_cfg_coef"]),
        "min_cfg_coef": float(params["min_cfg_coef"]),
        "decoding_steps": list(params["decoding_steps"]),
        "span_arrangement": str(params["span_arrangement"]),
    }


def apply(model: Any, values: Mapping[str, Any] | None = None) -> dict[str, Any]:
    """Push resolved MAGNeT sampling onto the loaded model. Duration stays on the checkpoint."""
    kwargs = generation_kwargs(values)
    model.set_generation_params(**kwargs)
    return kwargs


def persist_effective(params: MutableMapping[str, Any]) -> dict[str, Any]:
    resolved = effective(params)
    params["magnet"] = {
        "use_sampling": resolved["use_sampling"],
        "top_k": resolved["top_k"],
        "top_p": resolved["top_p"],
        "temperature": resolved["temperature"],
        "max_cfg_coef": resolved["max_cfg_coef"],
        "min_cfg_coef": resolved["min_cfg_coef"],
        "decoding_steps": list(resolved["decoding_steps"]),
        "span_arrangement": resolved["span_arrangement"],
    }
    params["duration"] = DURATION_SECONDS
    return resolved


def cli_flags(values: Mapping[str, Any] | None = None) -> list[str]:
    params = effective(values)
    return [
        "--use-sampling",
        "true" if params["use_sampling"] else "false",
        "--temperature",
        str(params["temperature"]),
        "--top-k",
        str(params["top_k"]),
        "--top-p",
        str(params["top_p"]),
        "--max-cfg-coef",
        str(params["max_cfg_coef"]),
        "--min-cfg-coef",
        str(params["min_cfg_coef"]),
        "--decoding-steps",
        ",".join(str(step) for step in params["decoding_steps"]),
        "--span-arrangement",
        params["span_arrangement"],
    ]


def runner_argv(models_dir: str, params: Mapping[str, Any]) -> list[str]:
    resolved = validate_job(params)
    prompt = str(params.get("caption") or params.get("prompt") or "")
    if not prompt.strip() or "\0" in prompt:
        raise MagnetError("magnet_invalid_prompt")
    argv = [
        "--profile",
        PROFILE,
        "--models-dir",
        models_dir,
        f"--prompt={prompt}",
        "--duration",
        str(DURATION_SECONDS),
        "--seed",
        str(params["seed"]),
        *cli_flags(resolved),
    ]
    return argv


def parse_bool(value):
    normalized = str(value).strip().lower()
    if normalized in ("1", "true", "yes"):
        return True
    if normalized in ("0", "false", "no"):
        return False
    raise argparse.ArgumentTypeError("must be true or false")


def add_cli_arguments(parser: argparse.ArgumentParser) -> argparse.ArgumentParser:
    """Add MAGNeT-only flags. Shared --temperature/--top-k/--top-p/--use-sampling come from #285."""
    parser.add_argument("--max-cfg-coef", dest="max_cfg_coef", type=float)
    parser.add_argument("--min-cfg-coef", dest="min_cfg_coef", type=float)
    parser.add_argument("--decoding-steps", dest="decoding_steps")
    parser.add_argument("--span-arrangement", dest="span_arrangement", choices=SPAN_ARRANGEMENTS)
    return parser


def add_all_cli_arguments(parser: argparse.ArgumentParser) -> argparse.ArgumentParser:
    """Standalone parser for unique MAGNeT tests, including the shared AudioCraft sampling flags."""
    parser.add_argument("--use-sampling", type=parse_bool, default=None)
    parser.add_argument("--temperature", type=float)
    parser.add_argument("--top-k", dest="top_k", type=int)
    parser.add_argument("--top-p", dest="top_p", type=float)
    add_cli_arguments(parser)
    return parser


def from_args(args: Any) -> dict[str, Any]:
    values = {}
    for key in GENERATION_KEYS:
        value = getattr(args, key, None)
        if value is not None:
            values[key] = value
    return values

"""Offline separation of the pinned MVSep Mega 53 release."""
from contextlib import ExitStack
from pathlib import Path
import sys
import time

import torch
from torch.nn import functional as F
import yaml

from roformer import MegaRoformer


class ReleaseConfigLoader(yaml.SafeLoader):
    """Accept the tuple tag used in the upstream YAML as a plain sequence."""


ReleaseConfigLoader.add_constructor(
    "tag:yaml.org,2002:python/tuple", yaml.SafeLoader.construct_sequence,
)


def load_release(weights, configuration, roles):
    """Validate the published architecture and strictly load only tensor weights."""
    with open(configuration, encoding="utf-8") as stream:
        config = yaml.load(stream, Loader=ReleaseConfigLoader)
    spec = config["model"]
    expected = {
        "dim": 256, "depth": 12, "stereo": True, "num_stems": 53,
        "time_transformer_depth": 1, "freq_transformer_depth": 1,
        "linear_transformer_depth": 0, "dim_head": 64, "heads": 8,
        "mask_estimator_depth": 2, "mlp_expansion_factor": 2,
        "attn_dropout": 0, "ff_dropout": 0, "flash_attn": True,
        "stft_n_fft": 2048, "stft_hop_length": 512, "stft_win_length": 2048,
        "stft_normalized": False, "skip_connection": False,
    }
    bands = spec["freqs_per_bands"]
    if (
        any(spec[key] != value for key, value in expected.items())
        or len(bands) != 62 or sum(bands) != 1025 or min(bands) < 1
        or tuple(config["training"]["instruments"]) != tuple(roles) or len(roles) != 53
        or config["training"]["model_type"] != "bs_roformer"
        or not spec.get("zero_dc", True)
        or config["audio"]["sample_rate"] != 44100 or config["audio"]["num_channels"] != 2
        or config["inference"]["chunk_size"] != 882000 or config["inference"]["num_overlap"] != 2
        or config["inference"]["normalize"]
    ):
        raise ValueError("Unsupported MVSep Mega 53 release configuration")
    with torch.device("meta"):
        model = MegaRoformer(bands, len(roles))
    # The official state dict carries a reference to torch's fixed GELU
    # operator in its metadata. Permit that specific symbol in the restricted loader.
    with torch.serialization.safe_globals([torch._C._nn.gelu]):
        state = torch.load(weights, map_location="cpu", weights_only=True, mmap=True)
    state.pop("_metadata", None)
    if not all(type(tensor) is torch.Tensor and tensor.dtype in (torch.float16, torch.float32)
               for tensor in state.values()):
        raise ValueError("Unexpected checkpoint tensor format")
    model.load_state_dict(state, strict=True, assign=True)
    return model.eval()


def separate_chunk(model, audio, heads, device):
    """Run the transformer and selected mask heads on device and reconstruct on CPU."""
    window = torch.hann_window(2048)
    spectrum = torch.stft(audio, 2048, hop_length=512, window=window, return_complex=True)
    features = torch.view_as_real(spectrum.permute(2, 1, 0).contiguous()).flatten(1).to(device)
    with torch.autocast(device_type="cuda", enabled=device == "cuda"):
        features = model.features(features)
        for role, head in heads.items():
            mask = head(features).float().cpu().reshape(-1, 1025, 2, 2)
            mask = torch.view_as_complex(mask).permute(2, 1, 0)
            estimate = spectrum * mask
            estimate[:, 0] = 0  # Upstream zero_dc defaults to true for this release.
            yield role, torch.istft(estimate, 2048, hop_length=512,
                                    window=window, length=audio.shape[-1])


def needed_heads(outputs):
    heads = set()
    for role in outputs:
        if role == "instrumental":
            heads.add("vocal")
        elif role != "residual":
            heads.add(role.removeprefix("no_"))
    return heads


def write_chunk(streams, original, native, muted):
    """Derive complementary and residual tracks from the audible default mix."""
    difference = original.clone() if "residual" in streams else None
    for role, stream in streams.items():
        if role == "residual":
            continue
        if role == "instrumental":
            stem = original - native["vocal"]
        elif role.startswith("no_"):
            stem = original - native[role[3:]]
        else:
            stem = native[role]
        if difference is not None and role not in muted:
            difference.sub_(stem)
        write_frames(stream, stem)
    if difference is not None:
        write_frames(streams["residual"], difference)


def write_frames(stream, audio):
    if not torch.isfinite(audio).all():
        raise ValueError("BS-RoFormer produced non-finite samples")
    stream.write(audio.T.contiguous().numpy())


def infer(model, waveform, config, device, report):
    """Stream aligned estimates, retaining only overlapping chunks in memory."""
    import soundfile as sf

    outputs = config["outputs"]
    muted = set(config["muted_roles"])
    roles = config["roles"]
    required = needed_heads(outputs)
    heads = {role: model.mask_estimators[index].to(device=device, dtype=torch.float32)
             for index, role in enumerate(roles) if role in required}
    for module in (model.band_split, model.layers, model.final_norm):
        module.to(device=device, dtype=torch.float32)
    # The release uses 20 s windows. Keep the same alignment and 50% overlap
    # for long tracks while avoiding zero-padded 20 s inference for short clips.
    chunk = 882000
    step = chunk // 2
    frames = waveform.shape[-1]
    fade = torch.linspace(0, 1, step)
    previous = None
    with ExitStack() as stack:
        streams = {
            role: stack.enter_context(sf.SoundFile(
                Path(config["output"]) / f"{role}.wav", "w", samplerate=44100,
                channels=2, subtype="FLOAT",
            )) for role in outputs
        }
        for first in range(0, frames, step):
            audio = waveform[:, first:first + chunk]
            length = audio.shape[-1]
            padded_length = max(2048, (length + 511) // 512 * 512)
            padded = F.pad(audio, (0, padded_length - length))
            estimates = dict(separate_chunk(model, padded, heads, device)) if heads else {}
            emitted = min(step, length)
            current = {role: stem[:, :emitted].clone() for role, stem in estimates.items()}
            if previous is not None:
                blend = fade[:emitted]
                for role, stem in current.items():
                    stem.mul_(blend).add_(previous[role][:, :emitted] * (1 - blend))
            write_chunk(streams, audio[:, :emitted], current, muted)
            previous = {role: stem[:, step:length].contiguous() for role, stem in estimates.items()}
            report(frames=first + emitted, total_frames=frames)


def separate(config, waveform, device, report):
    if not needed_heads(config["outputs"]):
        device = "cpu"
    print(f"BS-RoFormer inference device: {device}", file=sys.stderr, flush=True)
    started = time.monotonic()
    model = load_release(config["weights"], config["configuration"], config["roles"])
    if device == "cuda":
        torch.cuda.reset_peak_memory_stats()
    report(phase="separating")
    with torch.inference_mode():
        infer(model, waveform, config, device, report)
    telemetry = {"device": device, "seconds": round(time.monotonic() - started, 3)}
    if device == "cuda":
        telemetry["peak_accelerator_bytes"] = torch.cuda.max_memory_allocated()
    print(telemetry, file=sys.stderr, flush=True)
    report(**telemetry)

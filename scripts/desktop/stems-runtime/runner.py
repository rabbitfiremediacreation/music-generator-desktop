"""Run local stem adapters with pinned model architectures and weights."""

import json
import os
import random
import sys
from fractions import Fraction
from importlib.metadata import version
from pathlib import Path

RATE = 44100

# Constructor metadata from the two reviewed checkpoints. Upgrades must retain these shapes.
COMMON_MODEL = {
    'audio_channels': 2,
    'cac': True,
    'channels': 48,
    'channels_time': None,
    'context': 1,
    'context_enc': 0,
    'dconv_comp': 8,
    'dconv_depth': 2,
    'dconv_init': 0.001,
    'dconv_mode': 3,
    'depth': 4,
    'emb_scale': 10,
    'emb_smooth': True,
    'end_iters': 0,
    'freq_emb': 0.2,
    'growth': 2,
    'kernel_size': 8,
    'multi_freqs': [],
    'multi_freqs_depth': 3,
    'nfft': 4096,
    'norm_groups': 4,
    'norm_starts': 4,
    'rescale': 0.1,
    'rewrite': True,
    'samplerate': 44100,
    'segment': {'_type': 'fraction', 'numerator': 39, 'denominator': 5},
    'stride': 4,
    't_auto_sparsity': False,
    't_cape_augment': True,
    't_cape_glob_loc_scale': [5000.0, 1.0, 1.4],
    't_cape_mean_normalize': True,
    't_cross_first': False,
    't_dropout': 0.02,
    't_emb': 'sin',
    't_gelu': True,
    't_global_window': 100,
    't_group_norm': False,
    't_heads': 8,
    't_hidden_scale': 4.0,
    't_layer_scale': True,
    't_layers': 5,
    't_lr': None,
    't_mask_random_seed': 42,
    't_mask_type': 'diag',
    't_max_period': 10000.0,
    't_max_positions': 10000,
    't_norm_first': True,
    't_norm_in': True,
    't_norm_in_group': False,
    't_norm_out': True,
    't_sin_random_shift': 0,
    't_sparse_attn_window': 400,
    't_sparse_cross_attn': False,
    't_sparse_self_attn': False,
    't_sparsity': 0.95,
    't_weight_decay': 0.0,
    't_weight_pos_embed': 1.0,
    'time_stride': 2,
    'wiener_iters': 0,
    'wiener_residual': False,
}
MODEL_VARIANTS = {
    4: {
        'bottom_channels': 512,
        'sources': ['drums', 'bass', 'other', 'vocals'],
    },
    6: {
        'bottom_channels': 0,
        'sources': ['drums', 'bass', 'other', 'vocals', 'guitar', 'piano'],
    },
}


def report(**fields):
    print(json.dumps(fields, allow_nan=False), flush=True)


def inference_device(requested, mps_available, cuda_available=False):
    """Choose an available accelerator or honor the requested device."""
    if requested not in (None, "", "auto", "cpu", "mps", "cuda"):
        raise ValueError(f"Unsupported stem device: {requested}")
    available = {"cpu": True, "mps": mps_available, "cuda": cuda_available}
    if requested in available:
        return requested if available[requested] else "cpu"
    return next(device for device in ("mps", "cuda", "cpu") if available[device])


def selected_device(config):
    import torch

    explicit = config["inference"].get("backend")
    requested = explicit or os.environ.get("MUSIC_STEM_DEVICE")
    device = inference_device(requested, torch.backends.mps.is_available(), torch.cuda.is_available())
    if explicit and device != explicit:
        report(error="stem_backend_unavailable")
        raise ValueError(f"Requested stem backend unavailable: {explicit}")
    return device, explicit is None


def estimate_with_cpu_fallback(estimate, device, reset):
    """Run estimate(device) and retry once on the CPU if an accelerator fails.

    MPS can reject an operator or run out of unified memory on smaller Macs.
    reset() restores the random state so a repeated run with time shifts uses the
    same offsets as a CPU-only run. The switch is reported on stdout and the
    original error is kept in the engine log. CPU and input validation errors are
    propagated unchanged.
    """
    try:
        return estimate(device)
    except (RuntimeError, NotImplementedError) as error:
        if device == "cpu":
            raise
        print(f"Stem separation {device} inference failed, repeating on CPU: {error}", file=sys.stderr, flush=True)
        report(device="cpu", fallback=type(error).__name__)
    # Release the failed call's traceback and its tensors before the retry.
    reset()
    return estimate("cpu")


def verified_segments(forward, reference, same, stats):
    """Wrap a per-segment forward pass so that accelerator glitches cannot reach the stems.

    PyTorch 2.7.1 on MPS sporadically returns wrong results for large reductions
    (observed on an M5 Pro with macOS 26.6.2: GroupNorm and mean over ~8M values,
    up to half of the HTDemucs segments of a run). Correct passes are bit-identical and the
    faulty ones differ every time, so each segment runs twice. Agreeing passes are
    accepted. After a mismatch a third pass decides by majority, and only if it
    matches neither does reference(mix) recompute the segment on the CPU. stats
    counts the three outcomes for the engine log.
    """
    def run(mix):
        first, second = forward(mix), forward(mix)
        if same(first, second):
            stats["verified"] += 1
            return first
        third = forward(mix)
        if same(third, first) or same(third, second):
            stats["majority"] += 1
            return third
        stats["recomputed"] += 1
        return reference(mix)

    return run


def guarded_model(model, stats):
    """Return a copy of model for MPS whose segments pass verified_segments.

    The original stays on the CPU and serves as the reference implementation.
    """
    import copy

    import torch

    guarded = copy.deepcopy(model)
    guarded.forward = verified_segments(
        guarded.forward, lambda mix: model(mix.cpu()).to(mix.device), torch.equal, stats,
    )
    return guarded


def inspect(path):
    import numpy as np
    import soundfile as sf

    with sf.SoundFile(path) as audio:
        if not audio.frames or audio.channels not in (1, 2):
            raise ValueError("Expected nonempty mono or stereo audio")
        peaks = []
        for index in range(160):
            start = audio.frames * index // 160
            end = audio.frames * (index + 1) // 160
            peak = 0.0
            for _ in range(start, end, 65536):
                frames = audio.read(min(end - audio.tell(), 65536), dtype="float32")
                if not len(frames) or not np.isfinite(frames).all():
                    raise ValueError("Source contains unreadable or invalid samples")
                peak = max(peak, float(np.max(np.abs(frames))))
            peaks.append(peak)
        report(frames=audio.frames, rate=audio.samplerate, channels=audio.channels, peaks=peaks)


def load_model(path, expected):
    from demucs.htdemucs import HTDemucs
    from safetensors import safe_open

    with safe_open(path, framework="pt", device="cpu") as weights:
        metadata = weights.metadata()
        if metadata.get("klass") != "demucs.htdemucs.HTDemucs" or json.loads(metadata["args"]):
            raise ValueError("Unsupported Demucs checkpoint format")
        args = json.loads(metadata["kwargs"])
        approved = MODEL_VARIANTS.get(len(expected))
        if approved is None or args != {**COMMON_MODEL, **approved}:
            raise ValueError("Unreviewed Demucs architecture or constructor metadata")
        segment = args["segment"]
        if not isinstance(segment, dict) or segment.get("_type") != "fraction":
            raise ValueError("Missing Demucs segment length")
        args["segment"] = Fraction(segment["numerator"], segment["denominator"])
        if not 0 < args["segment"] <= 10:
            raise ValueError("Invalid Demucs segment length")
        if tuple(args["sources"]) != expected or args["samplerate"] != RATE or args["audio_channels"] != 2:
            raise ValueError("Incompatible Demucs source roles or timebase")
        model = HTDemucs(**args)
        model.load_state_dict({key: weights.get_tensor(key) for key in weights.keys()}, strict=True)
    return model.eval()


def resample_waveform(waveform, source_rate):
    """Keep torchaudio's frame-count calculation in float64 and the audio in float32."""
    import torch
    from torchaudio.functional import resample

    previous_dtype = torch.get_default_dtype()
    try:
        torch.set_default_dtype(torch.float64)
        return resample(waveform, source_rate, RATE)
    finally:
        torch.set_default_dtype(previous_dtype)


def read_waveform(config):
    import soundfile as sf
    import torch

    with sf.SoundFile(config["input"]) as source:
        source.seek(config["first"])
        audio = source.read(config["frames"], dtype="float32", always_2d=True)
        if len(audio) != config["frames"] or source.samplerate != config["source_rate"]:
            raise ValueError("Source changed after preflight")
        waveform = torch.from_numpy(audio.T.copy())
        if source.samplerate != RATE:
            waveform = resample_waveform(waveform, source.samplerate)
    if waveform.shape[0] == 1:
        waveform = waveform.expand(2, -1).contiguous()
    if waveform.shape[0] != 2 or not torch.isfinite(waveform).all():
        raise ValueError("Source contains invalid samples")
    return waveform


def write_samples(path, samples, expected_shape):
    import numpy as np
    import soundfile as sf

    if samples.shape != expected_shape or not np.isfinite(samples).all():
        raise ValueError(f"Invalid shape or samples in {Path(path).name}")
    sf.write(path, samples, RATE, subtype="FLOAT")


def write_wave(path, tensor, expected_shape):
    write_samples(path, tensor.T.contiguous().numpy(), expected_shape[::-1])


def align(request_path):
    import torch

    config = json.loads(Path(request_path).read_text(encoding="utf-8"))
    torch.set_num_threads(4)
    waveform = read_waveform(config)
    shape = (2, config["target_frames"])
    write_wave(config["output"], waveform, shape)


def save_demucs_project(config, waveform, stems):
    """Write the selected Demucs roles on the common project timeline."""
    def save(name, tensor):
        write_samples(Path(config["output"]) / f"{name}.wav", tensor, waveform.shape)

    report(phase="validating")
    save("original", waveform)
    for role in config["outputs"]:
        if role == "residual":
            save(role, waveform - sum(stems.values()))
        elif role == "instrumental" or role.startswith("no_"):
            excluded = "vocals" if role == "instrumental" else role.removeprefix("no_")
            save(role, sum(stem for name, stem in stems.items() if name != excluded))
        else:
            save(role, stems[role])


def prepare_native(request_path, work):
    """Apply the same range, resampling and channel conversion as the PyTorch path."""
    import torch

    torch.set_num_threads(4)
    config = json.loads(Path(request_path).read_text(encoding="utf-8"))
    waveform = read_waveform(config)
    write_wave(Path(work) / "input.wav", waveform, waveform.shape)


def finish_native(request_path, work):
    """Reconcile the native DC convention before deriving the requested project tracks."""
    import numpy as np
    import soundfile as sf

    config = json.loads(Path(request_path).read_text(encoding="utf-8"))

    def read(name):
        samples, rate = sf.read(Path(work) / f"{name}.wav", dtype="float32", always_2d=True)
        if rate != RATE or samples.shape[1] != 2 or not len(samples):
            raise ValueError(f"Invalid native audio: {name}")
        return samples

    waveform = read("input")
    roles = config["roles"]
    mean = np.float32(waveform.mean(dtype=np.float64))
    correction = mean - mean / np.float32(len(roles))
    stems = {}
    for role in roles:
        stem = read(role)
        if stem.shape != waveform.shape or not np.isfinite(stem).all():
            raise ValueError(f"Invalid native stem: {role}")
        stems[role] = stem - correction
    save_demucs_project(config, waveform, stems)


def reset_random_state():
    import torch

    torch.manual_seed(0)
    random.seed(0)


def release_accelerator_memory(device):
    import torch

    if device == "mps":
        torch.mps.empty_cache()
    elif device == "cuda":
        torch.cuda.empty_cache()


def separate(request_path):
    """Read the job request and dispatch to its pinned architecture."""
    import torch

    config = json.loads(Path(request_path).read_text(encoding="utf-8"))
    torch.set_num_threads(4)
    device, fallback = selected_device(config)
    if config.get("engine") == "bs-roformer":
        return separate_mega53(config, device, fallback)
    from demucs.apply import apply_model

    reset_random_state()
    print(f"Demucs inference device: {device}", file=sys.stderr, flush=True)
    report(phase="loading")
    model = load_model(config["weights"], tuple(config["roles"]))
    report(phase="preparing")
    waveform = read_waveform(config)

    # Use a common affine transform and share the DC offset across the estimates.
    reference = waveform.mean(0)
    mean = reference.mean()
    scale = reference.std(unbiased=False).clamp_min(1e-8)
    overlap = config["overlap"]
    options = config["inference"]
    segment = options["segment"]
    if segment is None and not options["no_split"] and config["quality"] == "fast":
        segment = min(float(model.segment), 4.0)
    normalized = ((waveform - mean) / scale)[None]

    segments = {"verified": 0, "majority": 0, "recomputed": 0}

    def estimate(target):
        """Run Demucs on target and return the estimates on the CPU.

        The full track stays on the CPU and only segments move. A single-window
        run (no_split) returns the device tensor, so it is copied back here.
        """
        network = guarded_model(model, segments) if target == "mps" else model
        try:
            return apply_model(
                network, normalized, shifts=options["shifts"], split=not options["no_split"],
                device=target, overlap=overlap, segment=segment,
                transition_power=options["transition_power"] or 1.0, num_workers=options["num_workers"],
            )[0].to(normalized.device)
        finally:
            release_accelerator_memory(target)

    report(phase="separating", device=device)
    with torch.inference_mode():
        estimates = estimate_with_cpu_fallback(estimate, device, reset_random_state) if fallback else estimate(device)
        if any(segments.values()):
            print(f"Demucs MPS segments: {segments}", file=sys.stderr, flush=True)
            report(segments=segments)
        estimates = estimates * scale + mean / len(model.sources)
        stems = {name: stem.T.numpy() for name, stem in zip(model.sources, estimates, strict=True)}
        save_demucs_project(config, waveform.T.numpy(), stems)


def mega53_adapter():
    # Isolated Python excludes the script directory. Add just the app-owned
    # adapter directory while importing the bundled modules.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    try:
        import mega53
    finally:
        sys.path.pop(0)
    return mega53


def separate_mega53(config, device, fallback):
    from functools import partial

    report(phase="loading")
    adapter = mega53_adapter()
    report(phase="preparing")
    waveform = read_waveform(config)
    estimate = partial(adapter.separate, config, waveform, report=report)
    if fallback:
        estimate_with_cpu_fallback(estimate, device, lambda: release_accelerator_memory(device))
    else:
        estimate(device)
    report(phase="validating")
    write_wave(Path(config["output"]) / "original.wav", waveform, waveform.shape)


def watch_parent():
    """Stop the adapter when the app closes its lifeline pipe."""
    if sys.platform == "win32":
        from _winapi import PeekNamedPipe
        from msvcrt import get_osfhandle
        from time import sleep

        # A blocking CRT read on stdin can deadlock native module imports on Windows.
        try:
            handle = get_osfhandle(0)
            while not PeekNamedPipe(handle)[0]:
                sleep(0.1)
        except OSError:
            pass
    else:
        os.read(0, 1)
    os._exit(1)


if __name__ == "__main__":
    if os.environ.get("MUSIC_STEM_LIFELINE") == "1":
        import threading
        threading.Thread(target=watch_parent, daemon=True).start()
    command, *args = sys.argv[1:]
    if command in ("probe", "probe-cuda"):
        print(f"Stem runtime: starting {command}", file=sys.stderr, flush=True)
        import torch

        print("Stem runtime: PyTorch imported", file=sys.stderr, flush=True)
        from demucs import __version__ as demucs_version
        from demucs.apply import apply_model
        from safetensors import safe_open
        from soundfile import SoundFile
        from torchaudio.functional import resample

        torch_version = "2.7.1" if sys.version_info[:2] == (3, 11) else "2.8.0"
        assert sys.version_info[:2] in ((3, 11), (3, 12))
        assert demucs_version == "4.0.1"
        assert all(callable(item) for item in (apply_model, safe_open, SoundFile, resample))
        assert version("torch").split("+")[0] == version("torchaudio").split("+")[0] == torch_version
        mega53_adapter()
        if command == "probe-cuda":
            if not torch.cuda.is_available():
                raise RuntimeError("CUDA driver or device is unavailable")
            data = torch.ones((16, 16), device="cuda")
            if (data @ data)[0, 0].item() != 16:
                raise RuntimeError("CUDA probe produced an invalid result")
        report(engine="demucs", version=demucs_version, torch=torch_version, mega53=True)
        print("Stem runtime: probe complete", file=sys.stderr, flush=True)
    elif command == "inspect":
        inspect(*args)
    elif command == "check":
        import torch
        torch.set_num_threads(2)
        model = load_model(args[0], tuple(args[1:]))
        report(segment=float(model.segment))
    elif command == "check-mega53":
        import torch

        torch.set_num_threads(4)
        mega53_adapter().load_release(args[0], args[1], args[2:])
        report(engine="bs-roformer", version="1")
    elif command == "separate":
        separate(*args)
    elif command == "align":
        align(*args)
    elif command == "prepare-native":
        prepare_native(*args)
    elif command == "finish-native":
        finish_native(*args)
    else:
        raise SystemExit("Unknown adapter operation")

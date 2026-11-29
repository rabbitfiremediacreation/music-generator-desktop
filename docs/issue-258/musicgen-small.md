# Issue 258 / 285 — MusicGen Small inference contract

Pinned AudioCraft: **1.3.0** at `72cb16f9fb239e9cf03f7bd997198c7d7a67a01c+desktop.1`. Weights/codec: `facebook/musicgen-small` revision `4c8334b02c6ec4e8664a91979669a501ec497792`. Shared T5-base: `a9723ea7f1b39c1eae772870f3b547bf6ef7e6c1`. Desktop runner: [`scripts/desktop/audiocraft-runtime/audiocraft_synth.py`](../../scripts/desktop/audiocraft-runtime/audiocraft_synth.py). Adapter: [`src-tauri/src/engine/audiocraft.rs`](../../src-tauri/src/engine/audiocraft.rs).

This profile is text-to-music only. The catalog precision is PyTorch CPU FP32 (`state_dict.bin`). There is no melody, stereo, MultiBand Diffusion, continuation, or quantized variant in the desktop pin. MAGNeT sampling is [#286](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/286). Shared request/editor/catalog/DB wiring for nested sampling is staged under [`.cache/issue-258/285`](../../.cache/issue-258/285/WIRING.md).

## Shared CFG interface

MusicGen CFG uses the common `cfg_scale` field from the Mimetic #258 contract. Do not set `capabilities.advanced`. Do not declare `inference.steps` (MusicGen has no diffusion steps).

| Layer | Contract |
| --- | --- |
| Catalog | `capabilities.inference.cfg_scale` `{ min: 0.0, max: 10.0, default: 3.0, step: 0.1 }` |
| Request | Existing optional `cfg_scale`. Nested `musicgen.cfg_coef` overrides it when present |
| Persistence | `enqueue_prepared` writes the effective CFG. Old jobs without `cfg_scale` and without `capabilities.inference` stay admissible |
| Restore | Repeat keeps stored `cfg_scale`. Missing CFG executes AudioCraft default **3.0** |
| Editor | CFG appears under **Erweitert**. Seed and duration stay on the main form. ACE extras stay hidden |
| Runner | `--cfg-coef` (AudioCraft name for the same CFG coefficient) |

## Parameter inventory

| Field | Type | Unit | Range | Default | Dependency | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `caption` | string | text | non-empty, no NUL, ≤ 8 KiB with style | (required) | frozen T5-base conditioner | Prompt + Style → caption | `--prompt=` |
| `duration` | float | seconds | 1–30 | form duration (AudioCraft method default 30; constructor 15) | truncated to 20 ms EnCodec frames at 50 Hz | Length slider, step 1 | `--duration` |
| `seed` | integer | — | `0..=2^32-1`, `-1` random | `-1` | `torch.manual_seed` after `set_generation_params` | Seed | `--seed` |
| `variants` | integer | jobs | 1–10 with a random seed | 1 | 1 with a fixed seed | Versions with a random seed | one runner job per variant |
| `cfg_scale` | float | CFG coefficient | 0.0–10.0 | **3.0** | classifier-free guidance | Erweitert → Guidance (CFG) | `--cfg-coef` |
| `musicgen.use_sampling` | bool | — | true/false | **true** | false → greedy argmax; temp/top-k/top-p unused | staged Erweitert | `--use-sampling` |
| `musicgen.temperature` | float | softmax | 0.0–5.0 | **1.0** | sampling mode | staged Erweitert | `--temperature` |
| `musicgen.top_k` | integer | tokens | 0–10000 | **250** | ignored when `top_p > 0` | staged Erweitert | `--top-k` |
| `musicgen.top_p` | float | nucleus | 0.0–1.0 | **0.0** (use top-k) | `0` disables nucleus | staged Erweitert | `--top-p` |
| `musicgen.two_step_cfg` | bool | — | true/false | **false** | two CFG forwards instead of batching | staged Erweitert | `--two-step-cfg` |

Not exposed (engine still applies its defaults):

| Field | Default | Why it stays fixed |
| --- | --- | --- |
| `extend_stride` | 18 s | Only used when duration > `max_duration` (30 s). Catalog max is 30 |
| melody chroma | — | `musicgen-small` has no `self_wav` conditioner |
| continuation prompt audio | — | runner calls `generate(descriptions)` only |
| MultiBand Diffusion decoder | off | not in the desktop runtime |
| `two_step_cfg` padding details | false | optional; forwarded when the nested object is stored |

Precision: CPU PyTorch FP32 only. Session `timeout_minutes` bounds the process, not the sampler.

## Actual runner values

Old jobs (`caption`, `duration`, `seed` only) now get explicit AudioCraft 1.3.0 defaults on the argv so the log matches what `MusicGen.set_generation_params` would have used:

```
--use-sampling true --top-k 250 --top-p 0 --temperature 1 --cfg-coef 3 --two-step-cfg false
```

A non-default request `{ "cfg_scale": 4.5, "musicgen": { "temperature": 0.8, "top_k": 50, "top_p": 0.9, "two_step_cfg": true } }` reaches the runner as `--cfg-coef 4.5 --temperature 0.8 --top-k 50 --top-p 0.9 --two-step-cfg true`. MAGNeT jobs reject a `musicgen` object and do not receive these flags.

`set_generation_params` is called before `torch.manual_seed`. WAV length is still `⌊duration × 50⌋ × 640` samples at 32 kHz mono PCM16.

## Old jobs

- Jobs recorded before this change have no `cfg_scale` and no `capabilities.inference` snapshot. Admission strips the new `inference` block. The adapter applies CFG 3.0, sampling on, top-k 250, top-p 0, temperature 1, two-step CFG off.
- Repeating a new job restores stored `cfg_scale`. Nested `musicgen.*` restore needs the staged `GenerateRequest.musicgen` field.
- Restoring a 1–9 s MusicGen duration currently clamps to 10 s in `songValues` (ACE-Step floor). Staged fix: clamp with the profile `min_duration`/`max_duration`.

## Tests

- Python: `python3 -m unittest test_audiocraft_synth.py` in `scripts/desktop/audiocraft-runtime` (defaults, invalid ranges, MAGNeT rejection, non-default CFG applied to `set_generation_params`, adapter argv accepted).
- Rust: `engine::audiocraft` adapter tests (old-job defaults on argv, non-default CFG 4.5, shared `cfg_scale` fallback, MAGNeT argv unchanged).

# Issue 258 / 290 — DiffRhythm 2 inference contract

Pinned runtime: DiffRhythm 2 source `7804f821b797b4f276090e1a9dcd37e97d9915d5`, weights `9aa15742e4889c0eb2e198db6fdab1facf1b6761`. Desktop runner: [`scripts/desktop/diffrhythm2-runtime/runner.py`](../../scripts/desktop/diffrhythm2-runtime/runner.py). Adapter: [`src-tauri/src/engine/diffrhythm2.rs`](../../src-tauri/src/engine/diffrhythm2.rs).

This profile is lyrics + text-style → mono WAV on **Linux x86-64 CUDA** only. There is no CPU, Metal, fp32, flex-attention, WAV-reference or fake-stereo variant in the desktop pin. Shared request/editor/catalog/DB wiring for steps and CFG is owned by [#287](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/287); the catalog `inference` block is staged under [`.cache/issue-258/290`](../../.cache/issue-258/290/WIRING.md).

## Shared CFG / steps interface

DiffRhythm uses the common `inference_steps` and `cfg_scale` fields from the Mimetic #258 contract. Do not set `capabilities.advanced`. Do not add a nested `diffrhythm2` request object for these two values. The Python runner still speaks upstream names `--steps` and `--cfg-strength`.

| Layer | Contract |
| --- | --- |
| Catalog | `capabilities.inference.steps` `{ min: 1, max: 200, default: 16 }` and `cfg_scale` `{ min: 0.0, max: 10.0, default: 2.0, step: 0.1 }` (staged) |
| Request | Existing `inference_steps` (`0` = 16) and optional `cfg_scale` (`null`/omitted = 2.0) |
| Persistence | After the catalog block lands, `enqueue_prepared` writes effective steps/CFG. Old jobs with `inference_steps: 0` and no `cfg_scale` stay admissible |
| Restore | Repeat keeps stored numbers. Missing values execute **16 / 2.0** |
| Editor | Controls appear under **Erweitert**. Lyrics, style, duration and seed stay on the main form |
| Runner | `--steps` / `--cfg-strength` → `CFM.sample_block_cache(steps=…, cfg_strength=…)` |

`CFM.sample_block_cache` in the pinned source defaults to 32 steps and CFG 1.0. Upstream `inference.py` and this app pin **16 / 2.0**. Those remain the job defaults.

## Evaluation status

- Catalog: `expert_only`, `noncommercial_evaluation`, empty `platforms`, one `evaluation_platforms` target (`linux` / `x86_64` / `cuda`). Provisional minima are 15 GiB RAM and 7.5 GiB VRAM.
- Bundle: `MUSIC_GENERATOR_DIFFRHYTHM2=1` and `MUSIC_GENERATOR_LINUX_BACKEND=cuda` on Linux x64 only.
- Adapter backend is always `"cuda"`. The runner refuses a CPU-only PyTorch build and refuses generation without `torch.cuda.is_available()`.
- Precision is forced **CUDA float16**. Hardware acceptance and packed CUDA lyrics-to-WAV timing remain pending. [Issue #131 notes](../qa/issue-131/README.md).

Do not relax those gates for editor work.

## Parameter inventory

| Field | Type | Unit | Range | Default | Dependency | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `lyrics` | string | UTF-8 | non-empty English/Mandarin after trim; with `style` ≤ 8 KiB; no NUL | required | `lyrics` + `lyrics_required` | Lyrics | `--lyrics=` |
| `style` | string | UTF-8 | non-empty; XLM-RoBERTa token limit at encode time | required | `style_description`; text MuLan only | Style description | `--style=` |
| `duration` | number | seconds | 10–210 finite | required | catalog min/max; lyric split is disabled for extended stitching | Length | `--duration=` |
| `seed` | integer | RNG | `0..=2^32-1`, `-1` random | `-1` | `torch.manual_seed` (CFM ignores its own seed argument) | Seed | `--seed=` |
| `variants` | integer | jobs | 1–10 with a random seed | 1 | 1 with a fixed seed | Versions with a random seed | one runner job per variant |
| `inference_steps` | integer | Euler ODE points | 1–200; `0` → default | **16** | `torch.linspace(0, 1, steps)` | Erweitert → Iterationen | `--steps=` |
| `cfg_scale` | number | CFG residual | 0.0–10.0; `< 1e-5` skips the unconditioned branch | **2.0** | classifier-free guidance | Erweitert → Guidance (CFG) | `--cfg-strength=` |

Not exposed (engine still applies its pins):

| Field | Default | Why it stays fixed |
| --- | --- | --- |
| Device / dtype | CUDA float16 | Evaluation runner |
| `use_flex_attn` | `False` | Matches `inference.py`; not in the bundle |
| ODE method | `euler` | CFM constructor |
| `process_bar` | `False` | One-shot desktop job |
| Decoder `chunk_size` / `overlap` | 20 / 5 | Upstream decode path |
| Latent rate | 5 frames/s | Duration → latent frames |
| Output | mono PCM16 WAV | Decoder is mono; fake-stereo is not written |
| WAV style prompt | unsupported | Text MuLan only |
| Session timeout | `settings.timeout_minutes` | Start setting |
| Expert Mode | required to select the profile | Admission |

## Actual runner values

Old jobs (`lyrics`, `style`, `duration`, `seed`, `inference_steps: 0`) now get explicit pins on the argv:

```
--steps=16 --cfg-strength=2
```

A non-default request `{ "inference_steps": 32, "cfg_scale": 3.5 }` reaches Python inference as `sample_block_cache(..., steps=32, cfg_strength=3.5, process_bar=False)` without CUDA on this host.

WAV metadata records `effective_inference_steps` and `cfg_scale`.

## Instrumental runner experiment

The experimental runner flag `--instrumental` supplies `[start]`, `[intro]`, `[inst]`, `[outro]`, and `[end]` in place of `--lyrics`. The pinned upstream parser produces the same section IDs and stop tokens. The local probe passed those tokens through the pinned DiT and sampler with a small, randomly initialized model and obtained finite output latents. Audio verification requires the trained checkpoint on Linux with NVIDIA CUDA. Studio still uses the existing vocal mode. [Pinned upstream parser](https://github.com/ASLP-lab/DiffRhythm2/blob/7804f821b797b4f276090e1a9dcd37e97d9915d5/inference.py)

Run the updated launcher from the opt-in Linux CUDA bundle with verified model files.

```sh
diffrhythm2-synth --models /path/to/models/diffrhythm2 --output instrumental.wav \
  --instrumental --style "Acoustic jazz, piano and brushed drums" --duration 14 --seed 42
```

## Old jobs

- Jobs recorded before this change have `inference_steps: 0` and no `cfg_scale`. Admission stays valid. The adapter applies 16 / 2.0.
- Repeating a new job restores stored `inference_steps` and `cfg_scale` once the staged catalog `inference` block is live. Until then, generation_limits still rejects non-zero steps and any `cfg_scale` on this profile (`advanced` is false).

## Tests

- Python: `python3 -m unittest test_runner.py` in `scripts/desktop/diffrhythm2-runtime` (defaults, invalid ranges, CFG 0, non-default 32 / 3.5 on `sample_block_cache`).
- Rust: `engine::diffrhythm2` adapter tests (legacy argv 16 / 2, non-default `--steps=32 --cfg-strength=3.5`, out-of-range rejection).

# Issue 258 / 287 — Mimetic A0 inference contract

Pinned runtime: `mimetic-a0 + stable-audio-tools` revision `c4331b95f2db653c6268973a3096c8f0a77a4a61`. Weights/config revision `5f21e1807517cda2e6d72051cdb81dafc3931077`. Desktop runner: [`scripts/desktop/mimetic-runtime/generate_clip.py`](../../scripts/desktop/mimetic-runtime/generate_clip.py). Only the FP16 checkpoint is catalogued.

This note is the shared integration contract for sibling #258 engines. Do not add engine-specific request fields for diffusion steps or CFG. Declare ranges on the profile and reuse the fields below.

## Shared interface

| Layer | Contract |
| --- | --- |
| Catalog | Optional `capabilities.inference.{steps,cfg_scale}` with `min`, `max`, `default`, and optional `step` |
| Request | Existing `inference_steps` (`0` = model default). New optional `cfg_scale` (`null`/omitted = model default) |
| Validation | `generation_limits::validate_request` enforces declared ranges; rejects `cfg_scale` when the profile has no CFG range; still rejects ACE-Step-only extras when `advanced` is false |
| Persistence | `enqueue_prepared` writes the **effective** steps and CFG onto job `params`. Old jobs without those keys stay valid |
| Restore | Repeat/retry keep stored params. Missing steps/CFG execute catalog defaults. Saved `generation_profile` snapshots without `capabilities.inference` remain admissible |
| Policy | Non-advanced profiles that declare `inference.steps` expose that default as `recommended_steps` / `defaults.inference_steps` |
| Editor | Controls declared in `capabilities.inference` appear under **Erweitert**. Reset restores `range.default`. Compatible in-range values survive a model switch |
| Runner | Pass effective values. Mimetic flags: `--steps`, `--cfg-scale` |
| MCP / phone | Same request fields. Limits come from `get_generation_policy` |

Sibling engines own only their catalog `inference` block and runner mapping. Do not edit this shared editor/request/validation path for steps or CFG.

## Mimetic A0 dimensions

| Field | Type | Unit | Range | Default | Dependency | UI | Runner value | Revision |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `prompt` | string | text | non-empty, no NUL | (required) | T5 conditioner, 4/4 meter appended | Clip description | `--prompt=` | pinned clip runner |
| `bpm` | integer | beats/min | 1–300, and `240×bars/bpm ≤ 16` | (required) | 4/4 only | BPM | `--bpm` | pinned clip runner |
| `bars` | integer | 4/4 bars | `{1,2,4}` | (required) | duration `240×bars÷bpm` | Takte | `--bars` | pinned clip runner |
| `seed` | integer | — | `0..=2^32-1`, `-1` random | `-1` | unsigned 32-bit model seed | Seed | `--seed` | pinned clip runner |
| `inference_steps` | integer | diffusion steps | 1–200 | **50** | GPU/CPU; SAT default 250 is not used | Erweitert → Iterationen | `--steps` | `c4331b95…`, `mimetic_a0.generate` |
| `cfg_scale` | number | CFG scale | 1.0–15.0, step 0.5 | **6.0** | classifier-free guidance | Erweitert → Guidance (CFG) | `--cfg-scale` | same; SAT default is also 6 |
| `device` | enum | — | `mps` / `cpu` / `cuda` | platform backend | Metal → `mps` | (not in editor) | `--device` | launcher / profile platform |
| `apg_scale` | number | APG mix | fixed `1.0` | 1.0 | SAT APG; `1` = full APG | not exposed | `apg_scale=1.0` | SAT `generate_diffusion_cond` |
| `seconds_start` | number | seconds | fixed `0` | 0 | conditioner | not exposed | conditioning dict | pinned clip runner |
| `sample_size` | integer | samples | config window (16 s @ 48 kHz) | config | cropped to `⌊48000×240×bars÷bpm⌋` | not exposed | `sample_size=config` | weights `model_config.json` |
| peak normalize | number | linear | fixed `0.891` (−1 dBFS) | 0.891 | after crop | not exposed | `peak_normalise` | `mimetic_a0.generate` |
| precision | enum | — | FP16 weights; `half()` off CPU | FP16 | CPU loads FP16 tensors in FP32 | not exposed | `model.fp16.safetensors` | catalog precision FP16 |

`lm_temperature`, key, time signature, vocal language, lyrics, and ACE-Step `advanced` extras are not applicable. `capabilities.advanced` stays `false`.

## Effective values and old jobs

- New jobs store `params.inference_steps` and `params.cfg_scale` after defaulting (`0`/omitted → 50 and 6.0).
- Repeating a job restores those stored numbers in the editor.
- Jobs recorded before this change have no inference fields and no `capabilities.inference` snapshot. Admission accepts that snapshot. The runner applies 50 / 6.0. The editor shows those defaults.

## Unresolved for later #258 work

- `apg_scale` and sampler kwargs stay fixed; expose them only if a later audit shows user-facing effect.
- CPU-iteration warnings/dialogs remain ACE-Step `advanced` only. Mimetic policy backend is still `unknown`, so a ≥30-step warning would always fire.
- Session form preferences still share `inference_steps` across models when the value is in range. CFG is job-scoped, not a session preference.
- SAT accepts CFG outside 1–15; the product range is the agreed editor/runner window, not an upstream hard limit.

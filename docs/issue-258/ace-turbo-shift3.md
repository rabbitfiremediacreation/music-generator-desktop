# ACE-Step 1.5 TURBO-SHIFT3 (`acestep-v15-turbo-shift3`)

GitHub [#274](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/274) for [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Unique settings live in [`src-tauri/src/ace_turbo_shift3.rs`](../../src-tauri/src/ace_turbo_shift3.rs) and [`frontend/ace-turbo-shift3.ts`](../../frontend/ace-turbo-shift3.ts). Shared ACE transport is [#268](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/268); shared editor/request/catalog/DB is [#287](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/287). Integration notes: [`.cache/issue-258/274/INTEGRATION.md`](../../.cache/issue-258/274/INTEGRATION.md).

## Revision

| Pin | Value |
| --- | --- |
| Catalog / GGUF revision | `666ac70204440867d8c01ba4b119cc79c95b370a` (`models/catalog.json`) |
| ace-server source (macOS/Linux) | `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253` (`ServeurpersoCom/acestep.cpp`) |
| Engine label (macOS) | `b7ba6d9-sandbox2-steps200` |
| Engine label (Linux) | `b7ba6d9-steps200` |
| ace-server source (Windows) | `6013134c136d9fb4e970cf690e76925be9553da0` |
| Engine label (Windows) | `6013134-steps200` |
| Desktop iteration patch | `scripts/desktop/patches/acestep-iterations.patch` (and Windows twin): clamp **200**, not upstream 100 |
| Expert family | `acestep-v15-turbo-shift3` (Expert Mode only) |

GGUF metadata reports `turbo=yes`. Pinned `ops_resolve_params` then auto-sets **8 steps**, **guidance 1.0**, **shift 3.0** when those fields are 0/omitted. This family is trained for the shift-3 schedule; generic turbo uses the same engine autos, TURBO-SHIFT1 does not.

## Precisions

All five published weights share the same DiT contract (`recommended_steps: 8`):

| File | Precision | Bytes |
| --- | --- | --- |
| `acestep-v15-turbo-shift3-BF16.gguf` | BF16 | 4 791 642 048 |
| `acestep-v15-turbo-shift3-Q4_K_M.gguf` | Q4_K_M | 1 445 710 240 |
| `acestep-v15-turbo-shift3-Q5_K_M.gguf` | Q5_K_M | 1 700 140 192 |
| `acestep-v15-turbo-shift3-Q6_K.gguf` | Q6_K | 1 970 472 032 |
| `acestep-v15-turbo-shift3-Q8_0.gguf` | Q8_0 | 2 549 527 968 |

## Optional language model

Text-to-music still needs an ACE-Step 5 Hz LM to produce `audio_codes`. Cover, close-cover (`cover-nofsq`) and lego skip `/lm` and send audio (or codes) to `/synth` only. Expert Mode may pair any of:

| Family | Precisions in catalog |
| --- | --- |
| `acestep-5Hz-lm-0.6B` | BF16, Q8_0 |
| `acestep-5Hz-lm-1.7B` | BF16, Q8_0 |
| `acestep-5Hz-lm-4B` | BF16, Q8_0, Q6_K, Q5_K_M |

LM-only fields (`lm_temperature`, `lm_cfg_scale`, `lm_top_p`, `lm_top_k`, `lm_seed`, `use_cot_caption`, `lm_mode`) are ignored on synth-only tasks. Desktop `keep_caption` inverts to `use_cot_caption` (`true` keep → `false` CoT). Pinned `request_init` defaults CoT to **true**; the app default for new ACE jobs is **false**.

`lm_mode`: `generate` (codes + lyrics), `inspire` / `format` (no codes). The desktop text-to-music path always uses `generate`. The LM sampler consumes the low 32 bits of the song seed as `lm_seed`.

## Inventory

Pinned `AceRequest` (`src/request.h` at `b7ba6d9`) plus the desktop overlay (`peak_clip=0`, `output_format=wav16`, iteration limit 200). `0` on DiT numeric fields means runner auto-detect.

| Field | Type | Units | Values | Default (this family) | Runner auto if omitted | Dependencies | UI | Runtime mapping |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `inference_steps` | int | DiT steps | 1–200 (desktop); ACE docs recommend 1–20 for turbo | **8** (catalog + engine turbo auto) | 8 when `turbo=yes` | `custom_timesteps` overrides count | Advanced (shared ACE slider, 1–200). CPU session cap 30 does not change this default (8 < 30) | Job `inference_steps` → `/lm` and `/synth` `inference_steps`. Desktop `effective_steps` maps 0/missing → 8 because the filename contains `turbo` |
| `shift` | float | flow-matching shift | 0 = auto; editor 1.0–5.0; unique validate 0–5 | **3.0** | 3.0 when `turbo=yes`, else 1.0 | `custom_timesteps` overrides schedule | Unique Advanced slider (`AceTurboShift3Fields`) | Job `shift` or nested `ace.shift` → ace-server `shift`. Must be sent explicitly so TURBO-SHIFT3 is not confused with SHIFT1. Schedule: `t' = shift·t / (1+(shift-1)·t)` |
| `guidance_scale` | float | CFG | 0 = auto; unique validate 0–15 | **1.0** | 1.0 for every DiT | Turbo warns if `> 1.0` (distilled CFG); not clamped | Unique Advanced slider | Job `guidance_scale` / `ace.guidance_scale` → ace-server `guidance_scale` |
| `lm_temperature` | float | temperature | App slider 0.3–1.5; backend 0–3 | **0.85** | 0.85 | LM compose only; empty lyrics cap at 0.85 | Advanced (shared variance) | Job `lm_temperature` → `/lm` only |
| `lm_cfg_scale` | float | LM CFG | 0 = auto; unique validate 0–10 | **2.0** | 2.0 | LM compose only | Unique Advanced slider | Job `lm_cfg_scale` / `ace.lm_cfg_scale` → `/lm` `lm_cfg_scale` |
| `lm_top_p` | float | nucleus | (0, 1] | 0.9 | 0.9 | LM compose only | Advanced (shared ACE, after #268) | `/lm` `lm_top_p` |
| `lm_top_k` | int | tokens | ≥ 0; 0 disables | 0 | 0 | LM compose only | Advanced (shared ACE) | `/lm` `lm_top_k` |
| `use_cot_caption` | bool | — | true/false | App **false** (`keep_caption` default true) | Engine **true** | LM compose only | Direct (shared keep-caption) | `use_cot_caption = !keep_caption` |
| `seed` | int64 | — | -1 random; else ≥ 0 | -1 | random | Synth uses full seed; LM uses low 32 bits | Advanced | `seed` + derived `lm_seed` |
| `duration` | float | seconds | 10–600; extended 10–900 | 90 (form) | 30 if runner sees 0 | ACE-Step song profile | Direct | `/lm` + `/synth` `duration`; codes trimmed to 600 s / 3000 codes |
| `bpm` | int | BPM | 0 auto; else 51–200 form / 1–300 clip | 0 | unset | — | Direct | `/lm` `bpm` when > 0 |
| `caption` / `style`+`prompt` | string | UTF-8 | combined caption | required | — | — | Direct | `/lm` `caption` |
| `lyrics` | string | UTF-8 | `[Instrumental]` forces `vocal_language=unknown` | instrumental | — | — | Direct | `/lm` + `/synth` `lyrics` |
| `keyscale` | string | key name | picker set or custom | unset | unset | — | Advanced | `/lm` `keyscale` |
| `timesignature` | string | meter | `4`/`3`/`6`/`2` | unset | unset | — | Advanced | `/lm` `timesignature` |
| `vocal_language` | string | ISO → English name for LM | picker codes | `en` in form; omitted when instrumental | unset | spelled out only on the LM prompt | Direct (lyrics) | `/lm` gets `German` etc.; saved song keeps `de` |
| `custom_timesteps` | string | CSV of t | ≥ 2 finite floats, trailing x0 dropped | empty | empty | Overrides `inference_steps` and `shift` | Advanced (shared ACE) | `/synth` `custom_timesteps` |
| `solver` | enum | — | `euler`, `sde`, `dpm3m`, `stork4` | `euler` | `euler` | `stork_substeps` only with `stork4` | Advanced (shared ACE) | `/synth` `solver` |
| `dcw_scaler` / `dcw_mode` | float / enum | DCW gain | 0 disables; modes `low`/`high`/`double`/`pix` | 0 / `low` | 0 | — | Advanced (shared ACE) | `/synth` |
| `peak_clip` | int | percentile clip | 0–999 | **0** (desktop) | engine 10 | Desktop always sends 0 | Engine-fixed | `/synth` `peak_clip` |
| `output_format` | enum | — | `wav16` desktop | **wav16** | engine `mp3` | Desktop always sends wav16 | Engine-fixed | `/synth` `output_format` |
| `task_type` | enum | — | `text2music`, `cover`, `cover-nofsq`, `lego`, … | `text2music` | `text2music` | Remix skips LM | Remix UI / implicit | `/synth` `task_type`; remix also sets `audio_cover_strength` 0.4/0.2 |
| `lm_model` / `synth_model` | string | GGUF file | catalog files | selection | first registry match | LM required for text2music | Model picker | `/lm` `lm_model`, both stages `synth_model` |

Session settings that affect generation but are not per-job: `lm_device`, `timeout_minutes`, `cpu_iteration_behavior`, `vae_chunk`, `mode` (split LM). CPU iteration guidance still applies when requested steps ≥ 30; TURBO-SHIFT3’s recommended 8 does not trip it.

## Historical jobs

Jobs stored before this family exposed `shift` omit the field. Restoration must use the **then** engine auto (turbo → shift 3.0, steps 8 if `inference_steps` was 0/missing), not a later UI default. Stored `lm_temperature` and `inference_steps` stay as saved. `persist_effective` writes the resolved shift/guidance onto new and repeated jobs so a later repeat is bit-stable.

## Runner-boundary regression

Unique test [`src-tauri/tests/ace_turbo_shift3.rs`](../../src-tauri/tests/ace_turbo_shift3.rs) sends **12** steps (not 8) and **shift 4.0** (not 3.0) through editor materialization, the stored job JSON, `EngineClient::generate`, and mocked `/lm` + `/synth`. Cover path asserts LM fields are omitted.

# ACE-Step 1.5 TURBO-SHIFT1 generation parameters

Issue [#273](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/273) for [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Family: `acestep-v15-turbo-shift1`.

## Pinned runner

| Field | Value |
| --- | --- |
| Source | https://github.com/ServeurpersoCom/acestep.cpp |
| `source_revision` | `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253` |
| Engine label | `b7ba6d9-sandbox2-steps200` |
| Request schema | `src/request.h` / `request_init` in `src/request.cpp` |
| DiT autos | `ops_resolve_params` in `src/pipeline-synth-ops.cpp` |
| Desktop clamp | `scripts/desktop/patches/acestep-iterations.patch` raises the runner from 100 to 200 steps |

Precision variants share this contract: `BF16`, `Q4_K_M`, `Q5_K_M`, `Q6_K`, `Q8_0`. Catalog files `acestep-v15-turbo-shift1-*.gguf`. Shared VAE `vae-BF16.gguf`. Optional 5 Hz language models: `acestep-5Hz-lm-0.6B`, `1.7B`, `4B` (BF16/Q8_0, plus 4B Q5_K_M/Q6_K). Expert-only family.

TURBO-SHIFT1 is turbo (`is_turbo`). Engine auto **steps** are 8. Engine auto **shift** for any turbo checkpoint is **3.0**. This family's training schedule is **shift 1.0** (`t' = t`). New jobs must post `shift: 1.0`. Omitting the field makes the pinned runner use 3.0.

## Modes

| Mode | LM | Notes |
| --- | --- | --- |
| `text2music` (Studio generate) | Required | Rust always posts `/lm` then `/synth`. Empty `lm_model` is rejected by this family. |
| Remix `cover` / `cover-nofsq` | Skipped | Synthesis only. Cover strength is 0.4 (close) or 0.2 (cover), not a Studio control. |
| `lego` / extract / complete | Unsupported | HF model zoo: turbo variants do not support lego/extract/complete. |

`lm_mode` defaults to `generate`. CoT caption enrichment is `use_cot_caption` on `/lm`. The engine default is `true`. The app stores `use_cot_caption = !keep_caption` and the Studio currently always submits `keep_caption: true`, so the wire value is `false` unless MCP or a reused job sets otherwise. Phase 1 is skipped when caption, lyrics and metadata are already complete; `use_cot_caption` then has no effect.

## Parameter inventory

`UI` is the intended editor placement. Shared editor wiring is staged for #287 under `.cache/issue-258/273`. `Runner` is the JSON field posted to ace-server.

| Field | Type | Units | Bounds | Studio / catalog default | Engine auto if omitted | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `inference_steps` | integer | DiT steps | 1–200 | 8 (catalog, all precisions). CPU session cap 30 does not reduce 8. | 0 → 8 | Advanced (IT) | `inference_steps` |
| `guidance_scale` | float | CFG | 0–20 (family validate 0–15) | 1.0 | 0 → 1.0. Values > 1.0 **warn** on turbo and are kept (not clamped). | Advanced | `guidance_scale` |
| `shift` | float | flow-matching shift | 0–5 | **1.0** (SHIFT1 training) | 0 → **3.0** (turbo auto). Must post 1.0. | Advanced | `shift` |
| `lm_temperature` | float | temperature | 0.3–1.5 in the form; 0–3 at enqueue | 0.85 | 0.85 | Advanced (VAR) | `lm_temperature` |
| `lm_cfg_scale` | float | LM CFG | 0–10 family / 0–20 shared ACE | 2.0 | 2.0. Phase 1 CFG only when lyrics are set and `use_cot_caption=false`. | Advanced | `lm_cfg_scale` |
| `lm_top_p` | float | nucleus | 0–1 | 0.9 | 0.9 | Advanced | `lm_top_p` |
| `lm_top_k` | integer | tokens | 0–1000 | 0 (disabled) | 0 | Advanced | `lm_top_k` |
| `use_cot_caption` | bool | — | — | App `false` (`keep_caption` true) | Engine `true` | Direct (caption lock) | `use_cot_caption` |
| `lm_seed` | integer | 32-bit | 0–2³²−1 | Low 32 bits of the song seed | Random if −1 | EngineFixed (derived) | `lm_seed` |
| `seed` | integer | Philox | −1 or ≥0 | −1 random | Random | Advanced | `seed` |
| `duration` | float | seconds | 10–600, or 900 with opt-in | 90 | unset → 30 in synth resolve | Direct | `duration` |
| `bpm` | integer | BPM | 0 auto, else 51–200 in the form / 1–300 at enqueue | 0 | 0 | Direct | `bpm` |
| `keyscale` | string | — | picker keys | empty auto | empty | Advanced | `keyscale` |
| `timesignature` | string | — | `4`/`3`/`6`/`2` | empty auto | empty | Advanced | `timesignature` |
| `vocal_language` | string | — | picker codes | `en` for vocals | empty; `[Instrumental]` forces `unknown` in ace-server | Direct | `vocal_language` |
| `solver` | enum | — | `euler`, `sde`, `dpm3m`, `stork4` | `euler` | `euler` | Advanced | `solver` |
| `stork_substeps` | integer | substeps | 1–64 | 10 | 10 | Advanced | `stork_substeps` (only with `stork4`) |
| `dcw_scaler` | float | DCW gain | 0–2 | 0 disabled | 0 | Advanced | `dcw_scaler` |
| `dcw_high_scaler` | float | DCW high | 0–2 | 0 | 0 | Advanced | `dcw_high_scaler` (`double` mode) |
| `dcw_mode` | enum | — | `low`, `high`, `double`, `pix` | `low` | `low` | Advanced | `dcw_mode` |
| `custom_timesteps` | string | CSV schedule | ≥2 finite floats | empty | empty | Advanced | `custom_timesteps` (overrides steps and shift) |
| `adapter` / `adapter_scale` | string / float | LoRA | scale 0–4 | empty / 1.0 | empty / 1.0 | Advanced | `adapter`, `adapter_scale` |
| `output_format` | enum | — | wav16/wav24/wav32/mp3 | wav16 | mp3 | EngineFixed | `output_format` |
| `peak_clip` | integer | percentile | 0–999 | 0 (true peak) | 10 | EngineFixed | `peak_clip` |
| `lm_negative_prompt` | string | — | — | empty | empty | owned by #260 | forwarded if present |
| `lm_mode` | enum | — | `generate`, `inspire`, `format` | `generate` | `generate` | EngineFixed | `lm_mode` |
| `lm_model` | string | GGUF file | optional catalog families above | selected language model | first registry LM | Session / ModelPicker | `lm_model` |
| `synth_model` | string | GGUF file | this family's five files | selected synthesis | first registry DiT | Session / ModelPicker | `synth_model` |

Dependencies: `custom_timesteps` replaces the DiT step count and shift. `stork_substeps` is only valid with `solver=stork4`. Text2music needs an LM file; remix does not. CPU policy caps recommended Studio steps at 30 without changing the runner maximum. `shift` is independent of precision.

## Actual runner values

Family logic lives in `src-tauri/src/ace_turbo_shift1.rs`. Shared ACE transport (`src-tauri/src/engine/ace.rs`, owned by #268) already forwards `shift` and `guidance_scale` from stored job params. Nested `params.ace` overlays flat job fields. After `/lm`, synthesis controls are restored so language-model metadata cannot drop an explicit DiT value.

| Control | What the runner receives |
| --- | --- |
| `inference_steps` | `effective_steps`: 0 → 8 on this turbo family, otherwise min(requested, 200). Desktop probe: 0→8, 12→12, 200→200, 201→200. |
| `shift` | **Must be posted.** `persist_effective` writes 1.0 when omitted. Explicit values in (0, 5] are kept. Omitted on the wire → pinned turbo auto **3.0**. |
| `guidance_scale` | Omitted → 1.0. Turbo does not clamp values above 1.0; it logs a warning. |
| `lm_temperature` | Posted when set. Invented lyrics still cap at 0.85 in `generation.rs`. Unused on remix/lego. |
| `use_cot_caption` | Posted from stored `!keep_caption`. Engine would enrich the caption if this were omitted. |

Legacy songs without `shift` keep previous behaviour: they actually ran with turbo auto 3.0. `restoreFromSong` / `restore_shift` therefore load omitted shift as 3.0 so Repeat matches. The Model default button writes 1.0 for new jobs.

## Tests

- `src-tauri/src/ace_turbo_shift1.rs` consumed via `src-tauri/tests/ace_turbo_shift1.rs`: all five precisions, omitted shift → 1.0 (not 3.0), legacy restore → 3.0, persist + runner payload, LM required for text2music.
- `src-tauri/tests/ace_turbo_shift1.rs` `editor_non_default_steps_and_shift1_reach_the_pinned_ace_server`: 12 steps (not 8) and `shift: 1.0` through `EngineClient::generate` against a mock ace-server `/lm` and `/synth`.
- `frontend/ace-turbo-shift1.test.tsx`: descriptor, editor mapping, historical restore, unique Advanced fields.

## Integration

See `.cache/issue-258/273/INTEGRATION.md`. #268 owns `engine/ace.rs`. #287 owns `GenerateRequest`, catalog/DB persist, and the shared editor shell.

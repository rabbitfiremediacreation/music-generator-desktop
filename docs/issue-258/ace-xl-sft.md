# ACE-Step 1.5 XL-SFT generation parameters

Issue [#276](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/276) for [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Family: `acestep-v15-xl-sft`.

## Pinned runner

| Field | Value |
| --- | --- |
| Source | https://github.com/ServeurpersoCom/acestep.cpp |
| `source_revision` (macOS/Linux) | `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253` |
| Windows source revision | `6013134c136d9fb4e970cf690e76925be9553da0` |
| Engine label | `b7ba6d9-sandbox2-steps200` |
| Request schema | `src/request.h` / `request_init` in `src/request.cpp` |
| DiT autos | `ops_resolve_params` in `src/pipeline-synth-ops.cpp` |
| Desktop clamp | `scripts/desktop/engine-generation-limits.h` raises the runner from 100 to 200 steps |
| GGUF pin | `666ac70204440867d8c01ba4b119cc79c95b370a` |

Precision variants share this contract: `BF16`, `Q4_K_M`, `Q5_K_M`, `Q6_K`, `Q8_0`. Catalog files `acestep-v15-xl-sft-*.gguf`. Shared VAE `vae-BF16.gguf`. Optional 5 Hz language models: `acestep-5Hz-lm-0.6B`, `1.7B`, `4B` (BF16/Q8_0, plus 4B Q5_K_M/Q6_K).

XL-SFT is **not** turbo. Engine auto steps are 50 with shift 1.0 and guidance 1.0. Turbo autos (8 steps, shift 3.0) do not apply. Catalog `recommended_steps` is 80 on every precision; GPU Studio policy uses 80, CPU session cap 30. A stored `inference_steps: 0` still executes 50, not 80, so repeats of old jobs keep their historical engine auto.

## Precisions

| File | Precision | Bytes | SHA-256 | Catalog `recommended_steps` |
| --- | --- | ---: | --- | ---: |
| `acestep-v15-xl-sft-BF16.gguf` | BF16 | 9,978,530,784 | `c998effb0c3b447202c49242fd9ebf55ea7afccf766d4b4dd4ecedaed92bcbbb` | 80 |
| `acestep-v15-xl-sft-Q4_K_M.gguf` | Q4_K_M | 2,989,922,656 | `fa144d3ea8a892a11a43753070e40bb2105c5bfddb57c99d542fda22297bb1b5` | 80 |
| `acestep-v15-xl-sft-Q5_K_M.gguf` | Q5_K_M | 3,527,566,432 | `e7c5fdfa5075d666def2585b76f6537bba478ceedc54eec4d041538ce2fe3842` | 80 |
| `acestep-v15-xl-sft-Q6_K.gguf` | Q6_K | 4,098,812,960 | `b7af16f54b3181c5f0e4558410245cfa4d73dd2f0635cd7d14a76668fc49660c` | 80 |
| `acestep-v15-xl-sft-Q8_0.gguf` | Q8_0 | 5,305,828,704 | `d7b06fadab214375ef5ebcfa44bf4a10489ea364b119f5b9ecbcd870408bdab9` | 80 |

Q8_0 is the basic XL default. BF16/Q6/Q5/Q4 need Expert Mode. Generation settings do not vary by precision.

## Modes

| Mode | LM | Notes |
| --- | --- | --- |
| `text2music` (Studio generate) | Required | Rust always posts `/lm` then `/synth`. |
| Remix `cover` / `cover-nofsq` | Skipped | Synthesis only. Cover strength is 0.4 (close) or 0.2 (cover), not a Studio control. |
| `lego` (generated stems) | Skipped | Hardcoded 50 steps, guidance 1.0, shift 1.0. |

`lm_mode` defaults to `generate`. CoT caption enrichment is `use_cot_caption` on `/lm`. The engine default is `true`. The app stores `use_cot_caption = !keep_caption` and the Studio currently always submits `keep_caption: true`, so the wire value is `false` unless the XL-SFT Advanced control, MCP, or a reused job sets otherwise. Invented lyrics still cap `lm_temperature` at 0.85.

## Parameter inventory

`UI` is the intended editor placement. Shared editor wiring is staged for #287 under `.cache/issue-258/276`. `Runner` is the JSON field posted to ace-server.

| Field | Type | Units | Bounds | Studio / catalog default | Engine auto if omitted | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `inference_steps` | integer | DiT steps | 1–200 | 80 (catalog / GPU policy). CPU session cap 30. Form preference fallback 30. | 0 → 50 | Advanced (IT) | `inference_steps` |
| `guidance_scale` | float | CFG | 0–10 | 1.0 | 0 → 1.0 | Family Advanced | `guidance_scale` |
| `shift` | float | flow-matching shift | 0–10 | 1.0 | 0 → 1.0 | Family Advanced | `shift` |
| `lm_temperature` | float | temperature | 0.3–1.5 in the form; 0–3 at enqueue | 0.85 | 0.85 | Advanced (VAR) | `lm_temperature` |
| `lm_cfg_scale` | float | LM CFG | 0–10 | 2.0 | 2.0 | Family Advanced | `lm_cfg_scale` |
| `lm_top_p` | float | nucleus | (0, 1] | 0.9 | 0.9 | Advanced | `lm_top_p` |
| `lm_top_k` | integer | tokens | 0–10000 | 0 (disabled) | 0 | Advanced | `lm_top_k` |
| `use_cot_caption` | bool | — | — | App `false` (`keep_caption` true) | Engine `true` | Direct (caption lock) | `use_cot_caption` |
| `lm_mode` | enum | — | `generate`, `inspire`, `format` | `generate` | `generate` | EngineFixed | `lm_mode` |
| `lm_seed` | integer | 32-bit | 0–2³²−1 | Low 32 bits of the song seed | Random if −1 | EngineFixed (derived) | `lm_seed` |
| `seed` | integer | Philox | −1 or ≥0 | −1 random | Random | Advanced | `seed` |
| `duration` | float | seconds | 10–600, or 900 with opt-in | 90 | unset | Direct | `duration` |
| `bpm` | integer | BPM | 0 auto, else 51–200 in the form / 1–300 at enqueue | 0 | 0 | Direct | `bpm` |
| `keyscale` | string | — | picker keys | empty auto | empty | Advanced | `keyscale` |
| `timesignature` | string | — | `4`/`3`/`6`/`2` | empty auto | empty | Advanced | `timesignature` |
| `vocal_language` | string | — | picker codes | `en` for vocals | empty; `[Instrumental]` forces `unknown` in ace-server | Direct | `vocal_language` |
| `solver` | enum | — | `euler`, `sde`, `dpm3m`, `stork4` | `euler` | `euler` | Advanced | `solver` |
| `stork_substeps` | integer | substeps | 1–64 | 10 | 10 | Advanced | `stork_substeps` (only with `stork4`) |
| `output_format` | enum | — | wav16/wav24/wav32/mp3 | wav16 | mp3 | EngineFixed | `output_format` |
| `peak_clip` | integer | percentile | 0–999 | 0 (true peak) | 10 | EngineFixed | `peak_clip` |

Dependencies: `custom_timesteps` (common ACE, #268) replaces the DiT step count and shift. `stork_substeps` is only valid with `solver=stork4`. Text2music needs an LM file; remix and lego do not. CPU policy caps recommended Studio steps at 30 without changing the runner maximum. `#287` `cfg_scale` is treated as DiT `guidance_scale` when the latter is absent.

## Actual runner values

Unique payload builders live in [`src-tauri/src/ace_xl_sft.rs`](../../src-tauri/src/ace_xl_sft.rs). Common ACE transport (`src-tauri/src/engine/ace.rs`, applied from `generation.rs`) already forwards nested `params.ace` and flat `guidance_scale` / `shift` / `lm_cfg_scale`. After `/lm`, synthesis controls are restored so language-model metadata cannot drop an explicit DiT value.

| Control | What the runner receives today |
| --- | --- |
| `inference_steps` | `engine_steps`: 0 → 50 on XL-SFT, otherwise min(requested, 200). Desktop probe: 0→50, 80→80, 200→200, 201→200. |
| `shift` | Omitted → 1.0 on XL-SFT. Explicit 2.5 is posted to `/lm` and `/synth`. |
| `guidance_scale` | Omitted → 1.0. XL-SFT does not clamp values above 1.0 (turbo only warns). |
| `lm_temperature` | Posted when set. Invented lyrics still cap at 0.85. |
| `use_cot_caption` | Posted from stored `!keep_caption`. Engine would enrich the caption if this were omitted. Unique UI can turn it on. |

Legacy songs without these fields keep previous behaviour: 0 steps → 50, omitted shift/guidance → engine autos, omitted LM extras → ace-server `request_init` defaults.

## Tests

- `src-tauri/tests/ace_xl_sft.rs`: every precision vs catalog, engine vs catalog step defaults, legacy restore, optional LM CoT + invented-lyrics cap, nested `ace`/`cfg_scale`, pinned `--desktop-iteration-probe`, non-default 80 / 1.8 / 2.5 / CoT through `EngineClient::generate`.
- `frontend/ace-xl-sft.test.tsx`: family matcher, defaults, nested restore, model-change compatibility, Guidance slider and LM planning checkbox.

Shared editor/request/catalog/DB edits for #287 and extra ACE profile wiring for #268 are in [`.cache/issue-258/276`](../../.cache/issue-258/276).

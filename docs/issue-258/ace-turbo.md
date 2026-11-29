# ACE-Step 1.5 TURBO generation inventory (#271 / #258)

Family `acestep-v15-turbo` (all published precisions). Unique files: [`src-tauri/src/engine/ace_turbo.rs`](../../src-tauri/src/engine/ace_turbo.rs), [`frontend/ace-turbo.ts`](../../frontend/ace-turbo.ts), [`frontend/ace-turbo/AceTurboFields.tsx`](../../frontend/ace-turbo/AceTurboFields.tsx). Common ACE-Step HTTP transport is #268. Shared editor/request/catalog/DB is #287. Wiring patch: `.cache/issue-258/271`.

Not this issue: `acestep-v15-turbo-continuous-*`, `acestep-v15-turbo-shift1-*`, `acestep-v15-turbo-shift3-*`, `acestep-v15-xl-turbo-*`.

## Pinned runtime

| Item | Value |
| --- | --- |
| Engine | local `ace-server` / `libace-server-plugin.dylib` (`acestep.cpp`) |
| Desktop tag | `b7ba6d9-sandbox2-steps200` (macOS), `b7ba6d9-steps200` (Linux) |
| Source | https://github.com/ServeurpersoCom/acestep.cpp |
| Source revision | `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253` |
| Windows source | `6013134c136d9fb4e970cf690e76925be9553da0` with `acestep-iterations-windows.patch` |
| Step contract | `scripts/desktop/engine-generation-limits.h` (`turbo ? 8 : 50`, max 200) |
| Request schema | `src/request.h` / `request_init` in `src/request.cpp` |
| DiT autos | `ops_resolve_params` in `src/pipeline-synth-ops.cpp` |
| Weight catalog revision | `666ac70204440867d8c01ba4b119cc79c95b370a` |
| Adapter | `acestep.cpp` |

TURBO sets `is_turbo` on the GGUF. Engine auto steps are **8** with shift **3.0**. Guidance auto is **1.0** for every ACE-Step family; values above 1.0 are posted but the runner warns that distilled TURBO already internalizes CFG.

## Precisions

All five share the same DiT and LM request shape. The family is expert-only (`acestep-v15-turbo` is in `expert_families`).

| Precision | File | SHA-256 | Bytes |
| --- | --- | --- | --- |
| BF16 | `acestep-v15-turbo-BF16.gguf` | `c7b463b728cdce2f3d4e5205fc5747d0344ebfea37f19542f5236cd8a76cf462` | 4 791 642 080 |
| Q4_K_M | `acestep-v15-turbo-Q4_K_M.gguf` | `55b4d8514850f3d0f82536f37e99673aaf48df802b5ae5b153eea32a2e2daa5e` | 1 445 710 272 |
| Q5_K_M | `acestep-v15-turbo-Q5_K_M.gguf` | `a241c9a721e3704cb04b17ce6a40c9aa714d3ee5cf49c2219972020eb761f5a4` | 1 700 140 224 |
| Q6_K | `acestep-v15-turbo-Q6_K.gguf` | `693fc82977d9af2b5569238e363c11ae9b055d464f036d51127fba4eab016693` | 1 970 472 064 |
| Q8_0 | `acestep-v15-turbo-Q8_0.gguf` | `288f708a61cfc241013a98a62f98ba331f83fe34d0d3559acdd9b0f6a2f7cd6b` | 2 549 528 000 |

## Modes and optional LM planning

| Mode | LM | Notes |
| --- | --- | --- |
| `text2music` (Studio generate) | Required | Rust posts `/lm` then `/synth`. `lm_mode` must stay `generate` so audio codes exist. |
| Remix `cover` / `cover-nofsq` | Skipped | Synthesis only. LM CFG / top-p / CoT are rejected. |
| `lego` (generated stems) | Skipped | Hardcoded 50 steps, guidance 1.0, shift 1.0. Not a TURBO editor path. |

CoT caption enrichment is `use_cot_caption` on `/lm`. Engine default is `true`. The app stores `use_cot_caption = !keep_caption` and Studio currently always submits `keep_caption: true`, so the wire value is `false` unless the TURBO checkbox or a reused job sets otherwise. Invented lyrics still cap `lm_temperature` at 0.85.

Compatible LM files: `acestep-5Hz-lm-{0.6B,1.7B,4B}-*.gguf`. Size only changes quality/RAM, not the TURBO field set.

## Inventory

UI = Song editor today or unique `AceTurboFields` once #287 wires it. Runner = JSON field on `/lm` and/or `/synth`. Stored = job `params` after enqueue. Nested `params.ace` is the #268 family overlay; `params.ace_turbo` is this variant’s snapshot.

| Field | Type | Units | Bounds | TURBO default (new GPU job) | Historical default (old job / omitted) | Dependencies | UI | Actual runner value |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `inference_steps` | int | DiT steps | 1–200; 0 = auto | **8** (catalog and engine auto). CPU policy does not raise this. | **8** | `custom_timesteps` overrides | Advanced slider 1–200 | `/lm` and `/synth` `inference_steps`. Desktop: 0→8, 12→12, 200→200, 201→200. Unpatched upstream clamped at 100. |
| `guidance_scale` | float | CFG | 0–20; ≤0 = auto 1.0 | **1.0** | **1.0** | Distilled TURBO warns if >1, does not clamp | `AceTurboFields` | Copied from params / `ace` overlay. Else runner auto 1.0. |
| `shift` | float | flow shift | 0–10; ≤0 = auto | **3.0** | **3.0** | Shift GGUF families are different models | `AceTurboFields` | Posted when set. Omitted → 3.0 on TURBO, 1.0 on BASE/SFT. |
| `lm_temperature` | float | — | form 0.3–1.5; enqueue 0–3 | 0.85 engine / 1.2 form preference | 0.85 if null | Capped at 0.85 when LM invents lyrics | Advanced “variance” | `/lm` `lm_temperature` |
| `lm_cfg_scale` | float | LM CFG | 0–20 | **2.0** | **2.0** | LM present; remix rejects | `AceTurboFields` | Copied if present. Else runner 2.0. |
| `lm_top_p` | float | nucleus | (0, 1] | 0.9 | 0.9 | LM present | `AceTurboFields` | Family overlay copies it. |
| `lm_top_k` | int | tokens | 0 = off | 0 | 0 | LM present | `AceTurboFields` | 0 disables. |
| `lm_negative_prompt` | string | UTF-8 | ≤8 KiB, no NUL | empty | empty | LM present | `AceTurboFields` | Forwarded if non-empty. |
| `lm_mode` | enum | — | `generate` in Studio | `generate` | `generate` | `inspire`/`format` skip codes | EngineFixed | Always `generate` for this editor path. |
| `use_cot_caption` | bool | — | — | **false** | false if `keep_caption` true / missing | LM present | checkbox in `AceTurboFields` | `/lm` `use_cot_caption`. Engine default is true if omitted. |
| `keep_caption` | bool | — | — | true | true | Inverse of CoT | not shown; derived | not a runner field |
| `solver` | enum | — | `euler`, `sde`, `dpm3m`, `stork4` | `euler` | `euler` | `stork_substeps` only for stork4 | `AceTurboFields` advanced | Omitted today unless set; runner default euler. |
| `stork_substeps` | int | substeps | 1–64 | 10 | 10 | `solver=stork4` | `AceTurboFields` | Omitted unless stork4. |
| `dcw_scaler` / `dcw_high_scaler` / `dcw_mode` | float / float / enum | DCW gain | 0–2; `low`/`high`/`double`/`pix` | 0 / 0 / `low` | disabled | high scaler only in `double` | `AceTurboFields` advanced | Omit unless scaler > 0. |
| `custom_timesteps` | string | CSV | ≥2 finite floats | empty | empty | Overrides steps and shift | `AceTurboFields` advanced | Omit unless set. |
| `caption` / `lyrics` / `duration` / `bpm` / `keyscale` / `timesignature` / `vocal_language` / `seed` / `variants` | (shared ACE) | — | same as BASE | same as Studio ACE | saved | — | existing fields | same as #268 |
| `output_format` | enum | — | wav16/wav24/wav32/mp3 | hardcoded `wav16` | `wav16` | desktop-wide | EngineFixed | always `wav16` |
| `peak_clip` | int | percentile ppm | 0–999 | hardcoded **0** | 0 | runner default is 10 | EngineFixed | always 0 from the app |

CPU session recommendations stay 8 for TURBO (`min(8, 30)`). Remix does not run `/lm`.

## Actual runner values

Family transport in `src-tauri/src/engine/ace.rs` already copies `shift`, `guidance_scale`, `lm_cfg_scale` and the other ACE fields from flat params or nested `params.ace`. This variant’s `persist_effective` writes those fields plus `ace` / `ace_turbo` snapshots. `apply_runner_fields` fills TURBO autos (8 / 1.0 / 3.0) before the HTTP post.

| Control | What the runner receives |
| --- | --- |
| `inference_steps` | `effective_steps`: 0 → **8** on TURBO, otherwise min(requested, 200). Non-default regression uses **12**. |
| `shift` | Omitted → **3.0**. Explicit 2.5 is posted to `/lm` and `/synth`. |
| `guidance_scale` | Omitted → **1.0**. 1.4 is posted; values > 1.0 only warn. |
| `lm_cfg_scale` | Omitted → 2.0. Explicit 2.5 is posted when an LM is selected. |
| `use_cot_caption` | Posted from stored `!keep_caption`. Engine would enrich the caption if this were omitted. |

Legacy songs without these fields keep previous behaviour: 0 steps → 8, omitted shift/guidance → engine autos, omitted LM extras → ace-server `request_init` defaults.

## Tests

- Unique unit tests in `src-tauri/src/engine/ace_turbo.rs` and `frontend/ace-turbo.test.ts`.
- Runner-boundary: `src-tauri/tests/ace_turbo.rs` posts a 12-step / shift 2.5 / CFG 1.4 job through `EngineClient::generate` and checks `/lm` and `/synth`.
- Enqueue without `inference_steps` still stores **8** for this family.

## Integration contract

#268 should register `ace_turbo::turbo_profile()` in `profile_for_family` / `profile_for_synthesis` (family `acestep-v15-turbo` only; do not match `turbo-shift` / `turbo-continuous`). After overlay, call `ace_turbo::apply_runner_fields` so omitted DiT values become TURBO autos rather than BASE’s 50 / 1.0.

#287 should persist `ace_turbo::persist_effective` on enqueue, restore `aceTurboFromParams` into `AceTurboFields`, map CoT to `keep_caption: options.use_cot_caption !== true`, and keep `frontend/browser-preview.ts` unchanged.

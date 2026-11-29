# ACE-Step 1.5 SFT generation inventory (#269 / #258)

Family `acestep-v15-sft`. Unique files: [`src-tauri/src/engine/ace_sft.rs`](../../src-tauri/src/engine/ace_sft.rs), [`src-tauri/tests/ace_sft.rs`](../../src-tauri/tests/ace_sft.rs), [`frontend/ace-sft.ts`](../../frontend/ace-sft.ts), [`frontend/react/generation/AceSftFields.tsx`](../../frontend/react/generation/AceSftFields.tsx), [`frontend/ace-sft.test.tsx`](../../frontend/ace-sft.test.tsx). Common ACE-Step HTTP transport is #268. Shared editor/request/catalog/DB is #287. Wiring patch: [`.cache/issue-258/269`](../../.cache/issue-258/269/WIRING.md).

## Pinned runtime

| Item | Value |
| --- | --- |
| Engine | local `ace-server` / `libace-server-plugin.dylib` (`acestep.cpp`) |
| Desktop tag | `b7ba6d9-sandbox2-steps200` |
| Source | https://github.com/ServeurpersoCom/acestep.cpp |
| Source revision | `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253` |
| Step contract | `scripts/desktop/engine-generation-limits.h` (`DESKTOP_MAX_INFERENCE_STEPS = 200`) |
| Weight catalog revision | `666ac70204440867d8c01ba4b119cc79c95b370a` |
| Adapter | `acestep.cpp` |

SFT is not turbo: `is_turbo` is false, so omitted `inference_steps` become **50** and omitted `shift` becomes **1.0`. Guidance auto is **1.0** for every ACE-Step family. Catalog `recommended_steps` is **80** for every SFT precision (GPU policy). CPU policy caps that recommendation at **30**.

## Precisions

All five share the same DiT and LM request shape. None is expert-only (`acestep-v15-sft` is not in `expert_families`). Q8_0 is the Creator standard synthesis file.

| Precision | File | SHA-256 | Bytes |
| --- | --- | --- | --- |
| BF16 | `acestep-v15-sft-BF16.gguf` | `82db4849…eee282` | 4 791 642 016 |
| Q4_K_M | `acestep-v15-sft-Q4_K_M.gguf` | `2531bb61…9b33d0` | 1 445 710 208 |
| Q5_K_M | `acestep-v15-sft-Q5_K_M.gguf` | `ad8fd75d…0efb82` | 1 700 140 160 |
| Q6_K | `acestep-v15-sft-Q6_K.gguf` | `8ebf354d…35061b` | 1 970 472 000 |
| Q8_0 | `acestep-v15-sft-Q8_0.gguf` | `17f1984e…0059b70` | 2 549 527 936 |

Not this issue: `acestep-v15-base-*`, `acestep-v15-sftturbo50-*`, `acestep-v15-xl-sft-*`.

## Optional language model

Text2music in this app still routes ACE-Step through `/lm` then `/synth`. Catalog `required()` currently demands a language file. The optional LM **planning** controls are:

| Mode | Condition | Effect |
| --- | --- | --- |
| CoT caption | `use_cot_caption` | Runner default `true`. App currently stores `false` (`keep_caption: true`) so the user caption is kept. |
| Invented lyrics | lyrics omitted and not instrumental | App caps `lm_temperature` at **0.85** before `/lm`. Written lyrics keep the chosen temperature. |
| Instrumental | lyrics `[Instrumental]` | Runner forces `vocal_language` to `unknown`. |
| Remix / lego | `task_type` cover / lego | No `/lm` call. Owned with common ACE-Step transport (#268). |
| Missing LM file | empty `language` | Text2music still requires an LM file in the catalog `required()` path; cover/repaint/extract skip `/lm`. |

Compatible LM files: `acestep-5Hz-lm-{0.6B,1.7B,4B}-*.gguf`. Size only changes quality/RAM, not the SFT field set.

## Inventory

UI = Song editor today or the unique `AceSftFields` once #287 wires it. Runner = JSON field on `/lm` and/or `/synth`. Stored = job `params` after enqueue.

| Field | Type | Units | Bounds | SFT default (new GPU job) | Historical default (old job / omitted) | Dependencies | UI | Actual runner value |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `inference_steps` | int | DiT steps | 1–200; 0 = auto | **80** (catalog) | **50** (engine auto) | Not turbo | Advanced slider 1–200 | `/lm` and `/synth` `inference_steps`. Desktop probe: 0→50, 80→80, 200→200, 201→200. Unpatched upstream clamped at 100. |
| `guidance_scale` | float | CFG | 0–10; ≤0 = auto 1.0 | **1.0** | **1.0** | Turbo warns if >1; SFT does not | `AceSftFields` (not yet in shared Advanced) | Copied today if present in `params`. Else runner auto 1.0. |
| `shift` | float | flow shift | 0–10; ≤0 = auto | **1.0** | **1.0** | Turbo auto is 3.0 | `AceSftFields` | **Not** in current `EngineClient` FIELDS. Helper emits it. #268 should add it. |
| `solver` | enum | — | `euler`, `sde`, `dpm3m`, `stork4` | `euler` | `euler` | `stork_substeps` only for stork4 | `AceSftFields` | Always serialized by ace-server. App does not send it today; runner default euler. |
| `stork_substeps` | int | substeps | 1–64 | 10 | 10 | `solver=stork4` | `AceSftFields` | Omitted unless stork4. |
| `lm_temperature` | float | — | app form 0.3–1.5; enqueue 0–3; runner 0.85 | 0.85 | 0.85 if null | Capped at 0.85 when LM invents lyrics | Advanced “variance” | `/lm` `lm_temperature` |
| `lm_cfg_scale` | float | CFG | 0–10 | **2.0** | **2.0** (runner default; app rarely sent) | LM present | `AceSftFields` | Copied today if present. Else runner 2.0. |
| `lm_top_p` | float | — | (0, 1] | 0.9 | 0.9 | LM present | `AceSftFields` | Not copied by current FIELDS. |
| `lm_top_k` | int | — | 0 = off | 0 | 0 | LM present | `AceSftFields` | Not copied unless >0. |
| `use_cot_caption` | bool | — | — | **false** | false if `keep_caption` true / missing | LM present | checkbox in `AceSftFields`; form always sends `keep_caption: true` today | `/lm` `use_cot_caption`. Runner default is true if omitted. |
| `keep_caption` | bool | — | — | true | true | Inverse of CoT | not shown; derived | not a runner field |
| `caption` | string | UTF-8 | combined style+prompt, 8 KiB with lyrics | user / dice | saved | prompt+style | Prompt + Style | `/lm` `caption` |
| `lyrics` | string | UTF-8 | empty omitted | `[Instrumental]` or user | saved | instrumental | Lyrics | omitted when empty; present for vocals/instrumental tag |
| `duration` | float | seconds | 10–600; 900 with opt-in | 90 | saved | extended flag | Length slider | `/lm` and `/synth` duration. Synth codes capped at 600 s (3000 codes). |
| `bpm` | int | BPM | 0 = auto; form 51–200; clips 1–300 | 0 | saved | ACE advanced | BPM slider | omitted when 0 |
| `keyscale` | string | key name | listed keys or custom | `""` auto | saved | ACE advanced | Key select | omitted when empty |
| `timesignature` | string | `2`/`3`/`4`/`6` | those values | `""` auto | saved | ACE advanced | Time signature | omitted when empty |
| `vocal_language` | string | ISO then English name | en de fr es it pt ja ko zh ru | `en` for vocals, `""` instrumental | saved | vocals | Language | spelled-out name on `/lm`; ISO restored on the song |
| `seed` | i64 | — | -1 random; LM uses low 32 bits | -1 | saved resolved seed | variants increment | Seed | `/lm` `lm_seed` (u32) and `/synth` `seed` |
| `variants` | int | count | 1–50 API; Studio 1–10 with a random seed | 2 (prefs) / 1 on repeat | 1 on repeat | — | Versions with a random seed | one HTTP job per variant |
| `output_format` | enum | — | mp3, wav16, wav24, wav32 | hardcoded `wav16` | `wav16` | — | not editable | always `wav16` |
| `peak_clip` | int | percentile ppm | 0–999 | hardcoded **0** | 0 | runner default is 10 | not editable (session/export, not SFT) | always 0 from the app |
| `lm_model` / `synth_model` | string | filename | catalog files | selected | saved selection | required | model picker | always sent |
| `task_type` | enum | — | text2music, cover, cover-nofsq, lego, … | text2music | text2music | remix/lego override | implicit | omitted today; runner default text2music |
| `lm_seed` | u32 | — | low 32 bits of song seed | derived | derived | LM | not separate | set from song seed |
| `audio_codes` | string | 5 Hz tokens | duration×5 | from `/lm` | from `/lm` | LM stage | not editable | `/synth` only |
| `custom_timesteps` | string | CSV | ≥2 floats override steps+shift | unused | unused | expert DiT | not exposed | omit |
| `dcw_*` | float/enum | — | 0 disables | 0 | 0 | CVPR 2026 sampler | not exposed | omit |
| `adapter` / `vae` | string | — | registry | empty | empty | packaged defaults | not exposed | omit |
| `audio_cover_strength` | float | 0–1 | remix 0.4 close / 0.2 cover | n/a for text2music | n/a | remix | remix form | remix only (#268) |

Session settings that affect SFT generation but are not per-job DiT fields: `lm_device` (CPU LM process), compute backend, `vae_chunk`, timeout, CPU-iteration confirmation at ≥30 steps.

## Behaviour unique to SFT

- Engine auto steps **50**, catalog GPU default **80**, CPU recommended **30**. Turbo families use 8 / shift 3. Switching onto SFT from turbo replaces those turbo autos.
- Guidance > 1 is valid on SFT (turbo logs an oversaturation warning).
- All precisions share the same bounds. Store **effective** 80/1.0/1.0 on new jobs so a later catalog change does not rewrite old songs.
- Non-default runner-boundary case: **80 steps** (not engine auto 50) and **guidance 1.5** (not auto 1.0) through editor helper → stored job → `/lm` + `/synth` JSON, plus pinned `ace-server --desktop-iteration-probe 80` → `80`.

## Gaps left for siblings

- #268: register `ace_sft::profile` in `profile_for_family` / `profile_for_synthesis`. `overlay_runner_fields` already copies `shift`, `solver`, `lm_top_p`, `lm_top_k`.
- #287: enqueue `apply_model_defaults` for **new** SFT jobs only; `GenerationForm` mounts `AceSftFields`; restore on repeat must keep engine auto 50 when steps were omitted. Shared `ace: Option<AceOptions>` is the same nest XL-BASE uses.

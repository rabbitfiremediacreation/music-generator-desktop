# ACE-Step 1.5 SFTTURBO50 – generation inventory (#270 / #258)

Family `acestep-v15-sftturbo50` (standard 2B DiT). XL-SFTTURBO50 is [#277](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/277).

## Pinned revisions

| Layer | Pin | Source |
| --- | --- | --- |
| GGUF weights | `666ac70204440867d8c01ba4b119cc79c95b370a` | [Serveurperso/ACE-Step-1.5-GGUF](https://huggingface.co/Serveurperso/ACE-Step-1.5-GGUF/tree/666ac70204440867d8c01ba4b119cc79c95b370a) |
| acestep.cpp (macOS/Linux) | `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253` | `models/manifest.json` engines.macos/linux.source_revision |
| acestep.cpp (Windows) | `6013134c136d9fb4e970cf690e76925be9553da0` | `models/manifest.json` engines.windows.source_revision |
| Desktop step limit patch | 200 | `scripts/desktop/engine-generation-limits.h`, `acestep-iterations.patch` |
| ACE-Step 1.5 license/docs | `ca1e85fe9430179831e6bc6be790c332190a3866` | `models/catalog.json` ace_step_terms |

The GGUF card at that revision: **Turbo: 8 steps. SFT/Base: 32-50 steps. SftTurbo50: weight merge provides a little more richness from the SFT while maintaining the low number of Turbo steps.** A live ace-server log for the XL sibling reports `turbo=yes` and executes `steps=8, guidance=1.0, shift=3.0`. Standard SFTTURBO50 uses the same turbo metadata path.

## Precisions

| File | Precision | Bytes | SHA-256 | Catalog `recommended_steps` |
| --- | --- | ---: | --- | ---: |
| `acestep-v15-sftturbo50-BF16.gguf` | BF16 | 4,791,642,016 | `af24191ae7748e16e5d1860dbe37e581baea5a5d39a7bd479ca09c84fa023fc7` | 8 |
| `acestep-v15-sftturbo50-Q8_0.gguf` | Q8_0 | 2,549,527,936 | `3fab14cf0d8efa249edf49b6fd0392bac54f1a80514567a5ae4164853339ecb3` | 8 |

No Q6_K / Q5_K_M / Q4_K_M weights exist for this family in the pinned catalog. Expert Mode is required (`expert_families`). Generation settings do not vary by precision.

## Effective generation settings

Units and auto-detect come from pinned `src/request.cpp` (`request_init`) and `src/pipeline-synth-ops.cpp` (`ops_resolve_params`). Desktop execution uses `desktop_inference_steps` (limit 200) instead of the upstream clamp at 100.

| Field | Type | Unit | Request 0/omit | Effective default | Bounds | LM? | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `caption` | string | text | empty | required by app | ≤ 8 KiB with lyrics | LM prompt | Prompt+Style | `/lm` and `/synth` |
| `lyrics` | string | text | empty | `[Instrumental]` when instrumental | ≤ 8 KiB with caption | LM prompt | Lyrics | both; engine forces `vocal_language=unknown` when lyrics are `[Instrumental]` |
| `duration` | number | seconds | 0 → engine 30 | app 90 (form prefs) / stored job | 10–600, 10–900 with override | LM codes | Length | both |
| `bpm` | int | beats/min | 0 = auto | 0 | 0 or 1–300 (slider 50–200, 0 = AUTO) | LM metadata | BPM | both when ≠ 0 |
| `keyscale` | string | pitch class | empty = auto | empty | catalog keys | LM metadata | Advanced | both when set |
| `timesignature` | string | meter | empty = auto | empty | `4`/`3`/`6`/`2` | LM metadata | Advanced | both when set |
| `vocal_language` | string | ISO / name | empty | `en` in form; engine `unknown` if instrumental | picker codes | LM prompt | Lyrics | app spells ISO out for `/lm` only |
| `seed` | int64 | n/a | −1 = random | resolved per variant | −1 or ≥ 0 | LM uses low 32 bits as `lm_seed` | Advanced | both |
| `inference_steps` | int | DiT Euler steps | 0 = auto | **8** (turbo metadata) | 1–200 | no | Advanced iterations | both (app always sends effective) |
| `guidance_scale` | float | CFG | 0 = auto | **1.0** | 0–15; > 1.0 warned on turbo, allowed for this merge | no | Family Advanced | `/lm` and `/synth` via `overlay_runner_fields` (top-level or nested `ace`) |
| `shift` | float | timestep warp | 0 = auto | **3.0** (turbo) | 0–5 | no | Family Advanced | `/synth` via `VALUE_FIELDS` / `restore_synth_fields` (top-level or nested `ace`) |
| `lm_temperature` | float | sampling T | omit → 0.85 | 0.85 (form prefs may be 0.85–1.2) | 0–3 backend, 0.3–1.5 UI | **yes** | Advanced variance | `/lm`; capped at 0.85 when lyrics are invented |
| `lm_cfg_scale` | float | LM CFG | omit → 2.0 | 2.0 | 0–10 | **yes** | Family Advanced | `/lm` when stored |
| `lm_top_p` | float | nucleus | omit → 0.9 | 0.9 | (0, 1] | **yes** | not in first UI | `/lm` when stored |
| `lm_top_k` | int | vocab cap | omit → 0 | 0 (disabled) | ≥ 0 | **yes** | not in first UI | `/lm` when stored |
| `use_cot_caption` | bool | LM CoT | omit → true in engine | app stores `!keep_caption`; form sends `keep_caption: true` → **false** | bool | **yes** | hidden keep_caption | `/lm` |
| `output_format` | enum | container | engine mp3 | app **wav16** | wav16/mp3 | no | none (fixed) | `/synth` |
| `peak_clip` | int | percentile | engine 10 | app **0** (true peak) | 0–999 | no | none (fixed) | `/synth` |
| `solver` | enum | ODE | euler | euler | euler / stork | no | none (fixed) | `/synth` |
| `task_type` | enum | mode | text2music | text2music | text2music / cover / cover-nofsq / lego | LM only for text2music | remix UI | `/synth` |
| `audio_cover_strength` | float | cover mix | 1.0 | remix 0.4 close / 0.2 otherwise | 0–1 | no | remix | multipart `/synth` |
| `custom_timesteps` | string | schedule | empty | unused | 1.0→0.0 list | no | not in first UI | `/synth` |
| `dcw_*` | float/enum | dynamic CFG | 0 / low | unused | engine | no | not in first UI | `/synth` |
| `variants` | int | jobs | 1 | form prefs 2 | 1–50 API / Studio 1–10 with a random seed | n/a | Versions | not a runner field |

LM applicability: `/lm` runs for text-to-music. Cover, cover-nofsq and lego skip the language model. `lm_*` and `use_cot_caption` then have no effect.

## App transport today

`EngineClient::generate` calls `ace::validate_runner_values`, then `ace::overlay_runner_fields`, which copies `guidance_scale`, `shift`, `lm_cfg_scale`, and the other ACE VALUE/TEXT fields from the job (nested `ace { … }` overwrites top-level). It then overwrites `inference_steps` with `effective_steps` (filename contains `turbo` → **8**). It hard-sets `output_format=wav16`, `peak_clip=0`. After `/lm`, `restore_synth_fields` reapplies `inference_steps`, `guidance_scale`, and `shift` so LM metadata cannot drop them. Dedicated `runner_payload` in `src-tauri/src/ace_sftturbo50.rs` matches that contract. #268 wiring registers this family on `profile_for_family` / `profile_for_synthesis` (`matches` uses prefix `acestep-v15-sftturbo50-`, never XL).

## Defaults vs history

- New jobs with `inference_steps` 0/missing store **8**.
- Old jobs that already stored 8 keep 8.
- Old jobs without `guidance_scale`/`shift` restore UI defaults 1.0 / 3.0 without rewriting the saved JSON until a new enqueue.
- Form “Model default” restores 8 / 1.0 / 3.0 / 2.0.

## Regression

Editor value **12 steps**, guidance **1.5**, shift **2.0** through job params to `/lm` and `/synth`. See `src-tauri/tests/ace_sftturbo50.rs` and `frontend/ace-sftturbo50.test.tsx`.

## Shared-file wiring

#268 owns ACE transport. #287 owns editor/request/DB/catalog. Exact patches: `.cache/issue-258/270/`.

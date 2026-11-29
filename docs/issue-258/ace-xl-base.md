# ACE-Step 1.5 XL-BASE (`acestep-v15-xl-base`) — #275

Inventory of generation parameters for every published precision of ACE-Step 1.5 XL-BASE. Shared ACE transport is #268. Shared editor / request / catalog / DB wiring is #287. Unique code lives in `src-tauri/src/engine/ace_xl_base.rs`, `frontend/ace-xl-base.ts` and `frontend/ace-xl-base-fields.tsx`. Shared hunks are staged in `.cache/issue-258/275` (`268-ace-transport.patch`, `287-editor-request-db.patch`).

## Revisions

| Layer | Value |
| --- | --- |
| Catalog / GGUF weights | `666ac70204440867d8c01ba4b119cc79c95b370a` (`Serveurperso/ACE-Step-1.5-GGUF`) |
| Pinned ace-server source | `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253` (`ServeurpersoCom/acestep.cpp`) |
| Desktop engine label | `b7ba6d9-sandbox2-steps200` (`max_inference_steps` 200) |
| Official XL-BASE card | 50 steps, CFG 7.0, shift 3.0 (`ACE-Step/acestep-v15-xl-base`) |

## Precisions

`BF16`, `Q4_K_M`, `Q5_K_M`, `Q6_K`, `Q8_0`. Same limits, defaults and modes for every file. Family is not in `expert_families`. Stem / lego generation already accepts this family.

## Modes (pinned ace-server)

| Mode | LM | Notes |
| --- | --- | --- |
| `text2music` | required | Default desktop path. Empty `lm_model` falls through to the first registry LM; the app must pass an installed LM file. |
| `cover` / `cover-nofsq` | skipped | Desktop remix. Cover strength is hardcoded 0.2 / 0.4. |
| `repaint` | skipped | Not exposed in the editor. |
| `lego` | used by ace-server; desktop stem path skips LM | Desktop currently hardcodes 50 steps, guidance 1.0, shift 1.0. |
| `extract` / `complete` | extract skips LM; complete uses LM | Base/XL-BASE only. Not exposed in the editor. |

## Parameter inventory

Request values are the JSON fields on `/lm` and `/synth`. `0` / omitted on DiT fields select ace-server autos, which are **not** the official XL-BASE CFG settings.

| Field | Type | Units | Bounds | New-job default | Historical / runner auto | Dependencies | UI | Request value |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `inference_steps` | integer | DiT steps | 1–200 | **80** (catalog, GPU). CPU session cap 30 | **50** when 0 | `custom_timesteps` replaces the schedule | Advanced (shared iterations slider) | `inference_steps` |
| `guidance_scale` | float | CFG | 0–20 | **7.0** (official XL-BASE) | **1.0** when 0 (CFG off) | Turbo would clamp >1 to 1; XL-BASE is not turbo | Advanced (unique) | `guidance_scale` |
| `shift` | float | flow-matching | 0–10 | **3.0** (official XL-BASE) | **1.0** when 0 | `custom_timesteps` | Advanced (unique) | `shift` |
| `lm_temperature` | float | temperature | UI 0.3–1.5, runner 0–3 | 0.85 | 0.85 | Invented lyrics capped at 0.85. Unused for cover/repaint/extract | Advanced (shared variance) | `lm_temperature` |
| `lm_cfg_scale` | float | LM CFG | 0–20 | 2.0 | 2.0 | Phase 1 CoT forces 1.0. Unused when LM is skipped | Advanced (unique) | `lm_cfg_scale` |
| `lm_top_p` | float | nucleus | 0–1 | 0.9 | 0.9 | LM only | Advanced (not yet in unique extras) | `lm_top_p` |
| `lm_top_k` | integer | tokens | 0–1000 | 0 (off) | 0 | LM only | Advanced (not yet in unique extras) | `lm_top_k` |
| `use_cot_caption` | bool | — | — | `false` (`keep_caption: true`) | ace-server default `true` | LM phase 1 only | Direct (caption keep) | `use_cot_caption` |
| `duration` | float | seconds | 10–600, extended 900 | 90 (form preference) | LM picks if 0; FSM 10–600, else 120 | Extended opt-in | Direct | `duration` |
| `bpm` | integer | beats/min | 0 = auto, else 51–200 (form) / 1–300 (backend) | 0 | LM fills if 0 | — | Direct | `bpm` |
| `keyscale` | string | — | catalog keys or analysis | `""` auto | LM fills if empty | — | Advanced | `keyscale` |
| `timesignature` | string | numerator | `""`, `4`, `3`, `6`, `2` | `""` auto | LM fills if empty | — | Advanced | `timesignature` |
| `vocal_language` | string | BCP-47 / name | picker codes | `en` in UI; `""` if instrumental | LM fills if empty | Desktop spells codes out for the prompt | Lyrics | `vocal_language` |
| `seed` | int64 | — | `-1` random, else ≥0 | `-1` | resolved before synth; LM uses low 32 bits as `lm_seed` | variants add 0..n-1 | Advanced | `seed`, `lm_seed` |
| `lyrics` | string | — | 8 KiB with caption | `[Instrumental]` or user text | `""` invents lyrics | — | Direct | `lyrics` |
| `caption` | string | — | 8 KiB with lyrics | style + prompt | required | — | Direct | `caption` |
| `output_format` | string | — | wav16/mp3/… | desktop `wav16` | ace-server `mp3` | engine-fixed | Engine-fixed | `output_format` |
| `peak_clip` | integer | dB-ish | 0–999 | desktop `0` | ace-server `10` | engine-fixed | Engine-fixed | `peak_clip` |

## Defaults that must be sent

Pinned ace-server autos for non-turbo DiTs are 50 steps, guidance 1.0, shift 1.0. Official XL-BASE is CFG-capable (50 / 7.0 / 3.0). The catalog recommends **80** steps. Unique `apply_model_defaults` therefore writes 80 / 7.0 / 3.0 onto omitted new jobs so `/synth` does not silently disable CFG. Old jobs with missing or zero DiT fields keep the previous runner autos (50 / 1.0 / 1.0).

## Integration contract (#268 / #287)

1. `ace::profile_for_family` / `profile_for_synthesis` should return `ace_xl_base::profile()` for `acestep-v15-xl-base` (do not match this family with `contains("acestep-v15-base")`).
2. On enqueue of a new XL-BASE job, call `ace_xl_base::apply_model_defaults` then persist `inference_steps`, nested `ace.{guidance_scale,shift,lm_cfg_scale}` and `use_cot_caption`.
3. Restore / retry must not call `apply_model_defaults`.
4. Shared Advanced panel mounts `AceXlBaseFields` when `matches(selection.synthesis)` and submits `requestFromEditor`.
5. Desktop `EngineClient::generate` already forwards nested `ace` fields via #268 `overlay_runner_fields`.

## Test

`src-tauri/tests/ace_xl_base.rs` sends 120 steps, guidance 5.0, shift 2.0 (not 80 / 7 / 3) through `EngineClient::generate` and asserts both `/lm` and `/synth` receive them.

# ACE-Step 1.5 XL-SFTTURBO50 (`acestep-v15-xl-sftturbo50`)

GitHub #277 / parent #258. Unique profile files only; shared ACE lives in #268 and shared editor/request/catalog/DB in #287. Wiring: `.cache/issue-258/277/WIRING.md`.

## Pinned runtime

| Item | Value |
| --- | --- |
| Adapter | acestep.cpp / local ace-server |
| Engine label (macOS/Linux) | `b7ba6d9-sandbox2-steps200` |
| Source revision | `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253` |
| Windows source revision | `6013134c136d9fb4e970cf690e76925be9553da0` |
| Max DiT steps | 200 (`DESKTOP_MAX_INFERENCE_STEPS`) |
| Weights catalog revision | `666ac70204440867d8c01ba4b119cc79c95b370a` |
| Hugging Face | `Serveurperso/ACE-Step-1.5-GGUF` |
| GGUF turbo flag | `turbo=yes` (SFT distilled to turbo; the “50” is teacher quality, not the runtime default) |

## Precisions

All five published XL files. Catalog `recommended_steps` is 8 for each. Expert-only (`expert_families`).

| File | Precision | Bytes | SHA-256 |
| --- | --- | --- | --- |
| `acestep-v15-xl-sftturbo50-BF16.gguf` | BF16 | 9978530816 | `aef16e967740eeb1f91e145504fe9699fb31c423759fd4bc190683e535f3ba2c` |
| `acestep-v15-xl-sftturbo50-Q4_K_M.gguf` | Q4_K_M | 2989922720 | `7f7619d78037f9cfbe7b7816f758dc99f2841f48010da12eed732a8faef2eb0d` |
| `acestep-v15-xl-sftturbo50-Q5_K_M.gguf` | Q5_K_M | 3527566496 | `3d4db8b6ec02c1fd15889bb61be65ce474e3b291fa0ff53fe7be90cd819d3e6b` |
| `acestep-v15-xl-sftturbo50-Q6_K.gguf` | Q6_K | 4098813024 | `d43bad21c85c7a250815367b4c5f7fafdf6b8f7d21f9f27d8a3c47171cf79e7f` |
| `acestep-v15-xl-sftturbo50-Q8_0.gguf` | Q8_0 | 5305828768 | `ec6bef50f2aec3176aafa4836401394913f567ceb7a4d53a459948a8b5294e51` |

Standard SFTTURBO50 (#270) publishes only BF16 and Q8_0. Precision does not change DiT/LM defaults.

Required companions for text-to-music: one ACE language model (`acestep-5Hz-lm-{0.6B,1.7B,4B}` in supported quants) plus ACE dependencies `vae-BF16.gguf` and `Qwen3-Embedding-0.6B-Q8_0.gguf`.

## Modes

| Mode | LM | Notes |
| --- | --- | --- |
| text2music (default) | Required | `/lm` then `/synth`. Optional CoT caption planning (`use_cot_caption`). |
| cover | None | Remix; `audio_cover_strength` 0.2. |
| cover-nofsq (close) | None | Remix; `audio_cover_strength` 0.4. |
| lego | None | Stem-context synth; not an editor path for this family. Hard-coded 50 steps / CFG 1 / shift 1 in the current lego helper. |
| understand | Uses LM | Analysis, not generation. |

CPU vs GPU: catalog recommendation stays **8** on both (already below the CPU session cap of 30). Split mode only moves the optional LM onto CPU; DiT fields are unchanged.

## Generation parameters

UI placement: Direct = song form; Advanced = “Erweitert”; Session = start/settings; Engine-fixed = not user-editable.

| Field | Type | Units | Range | Model default | Engine auto (omit/0) | Depends on | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `inference_steps` | integer | DiT steps | 1–200 | **8** (catalog + turbo auto) | 8 when GGUF `is_turbo` | `custom_timesteps` | Advanced | `inference_steps` |
| `guidance_scale` | float | CFG | 0–15 (UI 0.5–5) | **1.0** | 0 → engine 1.0 | — | Advanced | `guidance_scale` |
| `shift` | float | flow-matching | 0–5 (UI 1–5) | **3.0** (turbo metadata) | 0 → engine 3.0 | `custom_timesteps` | Advanced | `shift` |
| `lm_temperature` | float | temperature | 0–3 (UI 0.3–1.5) | **0.85** | 0.85 | text2music LM | Advanced | `lm_temperature` |
| `lm_cfg_scale` | float | LM CFG | 0–10 (UI 0.5–5) | **2.0** | 2.0 | text2music LM | Advanced | `lm_cfg_scale` |
| `lm_top_p` | float | nucleus | (0, 1] | 0.9 | 0.9 | text2music LM | Advanced | `lm_top_p` |
| `lm_top_k` | integer | tokens | ≥ 0 | 0 | 0 | text2music LM | Advanced | `lm_top_k` |
| `use_cot_caption` | bool | — | true/false | app stores `false` via `keep_caption`; engine auto is true | true if omitted at ace-server | text2music LM | Direct | `use_cot_caption` |
| `duration` | float | seconds | 10–600 (900 with opt-in) | 90 (session pref) | — | not remix | Direct | `duration` |
| `bpm` | integer | BPM | 0 or 51–200 UI; 0–300 backend | 0 (auto) | 0 | — | Direct | `bpm` |
| `keyscale` | string | key | listed keys or empty | empty (auto) | omit | — | Advanced | `keyscale` |
| `timesignature` | enum | meter | `""`, `4`, `3`, `6`, `2` | empty (auto) | omit | — | Advanced | `timesignature` |
| `vocal_language` | enum | ISO | en/de/fr/es/it/pt/ja/ko/zh/ru | `en` | omit when instrumental | vocals | Direct | spelled-out name on `/lm`, ISO code stored |
| `seed` | integer | — | ≥ -1 | -1 (random) | — | variants | Advanced | `seed`; `/lm` also gets `lm_seed` (low 32 bits) |
| `lyrics` | string | UTF-8 | ≤ 8 KiB with caption | `[Instrumental]` or user text | — | instrumental | Direct | `lyrics` |
| `caption` | string | UTF-8 | style + prompt | composed | — | — | Direct | `caption` |
| `peak_clip` | integer | — | 0 | 0 | 0 | — | Engine-fixed | `peak_clip` |
| `output_format` | enum | — | `wav16` | `wav16` | `wav16` | — | Engine-fixed | `output_format` |
| `solver` | enum | — | euler/sde/dpm3m/stork4 | euler | euler | stork_substeps | Advanced (shared ACE) | `solver` |
| `lm_model` | string | file | catalog LM | selected LM | required for text2music | mode | Session | `lm_model` on `/lm` |
| `synth_model` | string | file | this family’s five files | selected XL-SFTTURBO50 | required | — | Session | `synth_model` |

Legacy jobs with `inference_steps` 0 or missing restore to **8**, not 50. Historical 50-step jobs keep 50.

## Non-default runner-boundary regression

Editor value **50 DiT steps** (plus guidance 1.4, shift 2.5, LM temperature 0.65, LM CFG 2.5, CoT off) is stored on the job and sent to both `/lm` and `/synth` as `inference_steps: 50` with `synth_model: acestep-v15-xl-sftturbo50-Q8_0.gguf`. Cover mode omits LM fields. Tests: `src-tauri/tests/ace_xl_sftturbo50.rs`, `frontend/ace-xl-sftturbo50.test.ts`.

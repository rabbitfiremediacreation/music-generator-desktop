# YuE2 3B generation parameters

Issue [#291](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/291) for [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Family: YuE2 3B (`yue2.cpp`).

## Pinned runner

| Field | Value |
| --- | --- |
| Source | https://github.com/ServeurpersoCom/yue2.cpp |
| `revision` | `e646d5228911ae1b81ac2a261115a255848ce85f` |
| `ggml_revision` | `ef4555b7aede4467a5de803b103615e0a5f30dd8` |
| Planner | `engine/yue2/yue-plan` |
| Synth | `engine/yue2/yue-synth` |
| Request schema | Yue2Request in [docs/ARCHITECTURE.md](https://github.com/ServeurpersoCom/yue2.cpp/blob/e646d5228911ae1b81ac2a261115a255848ce85f/docs/ARCHITECTURE.md) |
| Desktop pin | `models/yue2-runtime.json` |

Precision variants share this contract: `Q8_0`, `Q6_K`, `Q5_K_M`, `BF16`. Catalog files `yue2/YuE2-3B-*.gguf`. Shared VAE `yue2/YuE2-Vae-F32.gguf` only (never quantized). Apple Silicon Metal, 16 GiB minimum RAM except BF16 at 20 GiB.

The CLI writes one JSON body (`--request`) for both stages. Omitting a field is equivalent to the engine default. Desktop still injects two *app* defaults so old jobs stay bit-compatible: `steps` 32 and `peak_clip` 0.

## Stages

| Stage | Binary | When it runs | Notes |
| --- | --- | --- | --- |
| Score planning (AR ABC) | `yue-plan` | Instrumental jobs with no `abc` | Writes ABC, then synth reuses it. `--lm-seed` can differ from the JSON `lm_seed` on retry. |
| Score planning (in-synth) | `yue-synth` AR | Vocal jobs with empty `abc` | Same ABC stage inside the synth process. |
| Score reuse | none | Non-empty `abc` | Prefix tokenizes the supplied score; `cot` must be `full` or `melody`. Instrumental jobs rewrite Vocal→Ins first. |
| Semantic codes (AR) | `yue-synth` | Always unless `semantic_tokens` (not exposed) | 25 Hz codec tokens. CFG applies here. |
| Flow matching (NAR) | `yue-synth` | Always | Midpoint ODE, `steps` evaluations × 2. |
| VAE decode | `yue-synth` | Always | 48 kHz stereo, then `peak_clip` normalization, then `wav16`. |

`cot=off` skips the symbolic stage. Instrumental mode and custom ABC require `full` or `melody`.

## Parameter inventory

`UI` is the editor placement. Shared editor restore of generated scores is staged for #287 under `.cache/issue-258/291`. `Runner` is the JSON field written to `--request`.

| Field | Type | Units | Bounds | Studio / catalog default | Engine auto if omitted | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `style` | string | tags | required, ≤ 8 KiB with lyrics | form Style | empty | Direct | `style` (instrumental prefix `Instrumental, …, no vocals`) |
| `lyrics` | string | text | required unless instrumental | form Lyrics | empty | Direct | `lyrics` (`""` when instrumental) |
| `duration` | float | seconds | 10–360, or 900 with opt-in | 30 (legacy jobs accepted 60) | 360 | Direct | `duration` |
| `seed` | int64 | mt19937 | 0–2³²−1 or −1 | −1 random | −1 | Direct (Audio seed) | `seed` (resolved before enqueue) |
| `variants` | integer | jobs | 1–10 with a random seed | 1 | fixed seeds use one job in Studio | Versions with a random seed | one runner job per variant |
| `cot` | enum | — | `full`, `melody`, `off` | omit → `full` | `full` | Score and planning | `cot` |
| `abc` | string | ABC text | ≤ 16 KiB UTF-8, no NUL | omit | empty | Score and planning | `abc` |
| `lm_seed` | integer | Philox | −1 or 0–2³²−1 | audio seed; −1 randomizes per variant | −1 | Score and planning | `lm_seed` (must be ≥ 0 on the wire) |
| `abc_sampling.*` | see below | AR score | see sampling | omit → engine | checkpoint | Score sampling | `abc_sampling` |
| `steps` | integer | NAR midpoint steps | 1–200 | **32** | 32 | Synthesis | `steps` |
| `cfg_scale` | float | semantic CFG | −1 or 0–10 | omit → protocol | −1 | Synthesis | `cfg_scale` |
| `semantic_sampling.*` | see below | AR codes | see sampling | omit → engine | checkpoint | Audio token sampling | `semantic_sampling` |
| `peak_clip` | integer | ppm percentile | 0–999 | **0** (true peak) | 10 | Synthesis | `peak_clip` |
| `output_format` | enum | — | wav16/wav24/wav32/mp3 | wav16 | mp3 | EngineFixed | `output_format` |
| `timeout_minutes` | float | minutes | settings | 30 | n/a | Session | process timeout, not JSON |

Sampling objects, both stages (engine `request_init` bounds):

| Nested field | Type | Units | Bounds | ABC default | Semantic default |
| --- | --- | --- | --- | --- | --- |
| `temperature` | float | — | 0–5 | 0.7 | 1.0 |
| `top_p` | float | nucleus | (0, 1] | 0.9 | 0.95 |
| `top_k` | integer | tokens | ≥ 1 | 30 | 100 |
| `repetition_penalty` | float | — | > 0 | 1.005 | 1.2 |
| `penalty_window` | integer | tokens | 1–100 | 100 | 50 |
| `min_tokens` | integer | tokens | 0–`max_tokens` | 32 | 200 |
| `max_tokens` | integer | tokens | 1–32768 | 4096 | 9000 |

Not exposed (engine still applies its defaults): `lm_batch_size` 1, `synth_batch_size` 1, `semantic_tokens`, `source_tokens`/`source_start`/`source_end`, `adapters`, `mp3_bitrate`. Session `timeout_minutes` bounds the planner+synth wall clock.

Dependencies: `cot=off` forbids `abc` and instrumental. Non-empty `abc` skips `yue-plan`. Instrumental + empty `abc` requires `yue-plan`. Instrumental + `abc` rewrites Vocal melody onto Ins and is idempotent on reuse. It accepts groups with only an Ins voice and keeps chords written there. Meter and key changes between groups stay in both voices. A plan that hits the token limit loses its unfinished last group. `cfg_scale=-1` uses protocol 1.0 in `full`/`melody` and 1.01 in `off`. Sampling omitted uses the checkpoint table above. Quantization does not change any field.

## Actual runner values

Rust transport lives in `src-tauri/src/engine/yue2.rs`. `Yue2Options` flatten onto the CLI JSON. After a run, `result_meta.abc` holds the score `yue-synth` received so a repeat can reuse it. A score that `yue-synth` planned itself is in `result_meta.planned_score`; the Labs sheets and the Labs recording with the other model read it.

| Control | What the runner receives today |
| --- | --- |
| `steps` | Omitted → 32. Explicit 19 is written to `--request` for every quant (see engine tests). |
| `peak_clip` | Omitted → **0**, not engine 10. Explicit 30 is forwarded. |
| `lm_seed` | Omitted → song `seed`. −1 is replaced at enqueue. |
| `cot` / `cfg_scale` / sampling | Omitted on the wire; CLI fills `full` / −1 / checkpoint sampling. |
| `abc` | Trimmed; instrumental scores pass through `instrumental_score` before the JSON is written. |
| `output_format` | Always `wav16`. |
| `source_song_id` | Never sent. It links the song whose score `abc` holds, see [ACE Music v1 Flash](../ace-music-flash.md#mit-dem-anderen-modell-neu-aufnehmen-labs). |

Legacy songs without a `yue2` object keep previous behaviour: 32 steps, true-peak normalization, planning seed = audio seed, engine `cot`/`cfg_scale`/sampling. Jobs saved before `yue2_options` / with `max_variants` 1 / with `max_duration` 60 still reopen.

## Tests

- `src-tauri/src/engine/yue2/options.rs`: pinned quants, legacy peak 0, score reuse vs `cot=off`.
- `src-tauri/src/engine/yue2.rs`: omitted defaults on the CLI JSON; non-default 19 steps, CFG 1.25, sampling and reused ABC through `--request` for Q8_0 / Q6_K / Q5_K_M / BF16.
- `src-tauri/src/engine/yue2/score.rs`: instrumental rewrite is stable under reuse.
- `frontend/yue2/inventory.test.ts`: descriptor, generated-score restore, editor validation.
- Existing `frontend/react/generation/GenerationForm.test.tsx` still submits non-default YuE2 fields on the generate request.

## Shared-file wiring

#291 owns `src-tauri/src/engine/yue2*` and `frontend/yue2/*`. #287 owns editor/request/catalog/DB. Exact patches: `.cache/issue-258/291/`.

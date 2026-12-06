# ACE-Step 1.5 TURBO-CONTINUOUS (`#272`)

Family `acestep-v15-turbo-continuous` (every published GGUF precision). Unique settings live in [`frontend/ace-turbo-continuous.ts`](../../frontend/ace-turbo-continuous.ts) and [`src-tauri/src/ace_turbo_continuous.rs`](../../src-tauri/src/ace_turbo_continuous.rs). Shared ACE transport is [#268](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/268). Shared editor/request/catalog/DB is [#287](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/287). Cross-cutting wiring is staged in `.cache/issue-258/272`.

Standard TURBO is [#271](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/271). Shift-1 / shift-3 are [#273](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/273) / [#274](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/274). `matches()` only accepts the `acestep-v15-turbo-continuous-` prefix.

## Revisions

| Pin | Value |
| --- | --- |
| Engine source (macOS/Linux) | `https://github.com/ServeurpersoCom/acestep.cpp` @ `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253` |
| Engine label | `b7ba6d9-sandbox2-steps200` (`max_inference_steps` 200) |
| Engine source (Windows) | `6013134c136d9fb4e970cf690e76925be9553da0` (`6013134-steps200`) |
| Desktop iteration patch | [`scripts/desktop/patches/acestep-iterations.patch`](../../scripts/desktop/patches/acestep-iterations.patch) raises the upstream 100-step clamp to 200 |
| Catalog / GGUF | `666ac70204440867d8c01ba4b119cc79c95b370a` |
| ACE-Step license tree | `ca1e85fe9430179831e6bc6be790c332190a3866` |

Verified against pinned `request.h` / `request.cpp` / `ops_resolve_params` at `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253`. GGUF metadata `is_turbo` is true for every TURBO-CONTINUOUS precision. Filename `*turbo*` is how the desktop `effective_steps` helper matches the same 8-step auto.

The packaged `ace-server` in this worktree is a thin Mach-O wrapper; the request schema is the pinned acestep.cpp `AceRequest`. Omitted DiT `inference_steps` / `guidance_scale` / `shift` auto-detect from `is_turbo` (`steps=8`, `guidance=1.0`, `shift=3.0`).

## Unique DiT behaviour

The continuous checkpoint is guidance-distilled turbo and was trained to cover flow-matching **shift 1–5 internally**. DiffSynth’s example therefore sends neither step count nor shift. The pinned ace-server still auto-sets `shift = 3.0` when the field is omitted on any turbo GGUF. This family **omits `shift` on the wire** so auto-detect stays in force and the checkpoint is not pinned to one discrete-turbo value. There is no shift slider.

Optional `custom_timesteps` is the unique override: a descending CSV in `[0, 1]` whose last value is the x0 target the sampler drops (`N` numbers → `N-1` steps). That overrides both `inference_steps` and `shift`. Recommended 8-step curve:

`0.97,0.76,0.615,0.5,0.395,0.28,0.18,0.085,0`

## Precisions and dependencies

All five published weights are expert-only (`expert_families` includes `acestep-v15-turbo-continuous`). Catalog `recommended_steps` is 8 for each file. Generation settings do not vary by precision.

| File | Precision | Bytes | SHA-256 |
| --- | ---: | ---: | --- |
| `acestep-v15-turbo-continuous-BF16.gguf` | BF16 | 4 791 642 080 | `ead4b8717f7297f96cda6dc3d37d69504b007cbb6d79e1c8c931337019bfc377` |
| `acestep-v15-turbo-continuous-Q4_K_M.gguf` | Q4_K_M | 1 445 710 240 | `695a304965672025cb55574ff3c78f4da2ad5239fc7ff678a275b93aecac26b5` |
| `acestep-v15-turbo-continuous-Q5_K_M.gguf` | Q5_K_M | 1 700 140 192 | `23d66597916bc9da2a214481dadb2bb301e12b7e50bac59372486e2ff7fc4f6b` |
| `acestep-v15-turbo-continuous-Q6_K.gguf` | Q6_K | 1 970 472 032 | `84fcd2612530ad1d8ec57a46e786db378f6af78e1071c3ee70d4396fc8909282` |
| `acestep-v15-turbo-continuous-Q8_0.gguf` | Q8_0 | 2 549 527 968 | `ed50670ad55ab53bd1c753529e3b6a8e58512e1c5f4df15426948c73fd407abf` |

Required with every precision: VAE `vae-BF16.gguf`, embedding `Qwen3-Embedding-0.6B-Q8_0.gguf`, and one optional 5 Hz language model (`acestep-5Hz-lm-{0.6B,1.7B,4B}`). Desktop `catalog.required` still demands a language file for text-to-music. Cover/lego skip `/lm`. Stem layer generation rejects this family (Base / XL Base only).

## Modes

| Mode | `task_type` | LM | Notes |
| --- | --- | --- | --- |
| Text-to-music | `text2music` | Required in the desktop catalog | Studio default. Desktop always posts `/lm` then `/synth`. |
| Cover | `cover` / `cover-nofsq` | Unused | Remix. Desktop sets `audio_cover_strength` 0.4 / 0.2. Still omit `shift`. |
| Lego / extract / complete | `lego` / `extract` / `complete` | Unused | Not offered for TURBO-CONTINUOUS in the stem UI. |
| LM-only planning | `lm_mode` `inspire` / `format` | Optional | Pinned ace-server accepts these; the desktop client always sends `generate`. |

CoT caption planning is `use_cot_caption`. Engine `request_init` defaults it to `true`. The Studio form always sends `keep_caption=true`, which stores `use_cot_caption=false`.

## Fields

Zero for `inference_steps` and `guidance_scale` means auto-detect from turbo metadata. Desktop enqueue replaces a stored `0` step count with 8 for this family. Session GPU recommended steps are the catalog 8; CPU policy still caps other ACE families at 30 but leaves 8 unchanged. `shift` is never sent.

| Field | Type | Unit | Limits | Default | Dependencies | UI | Actual request |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `inference_steps` | integer | DiT steps | 1–200 (desktop); omitted/0 → auto | Catalog/GPU **8**; engine auto 8 | `custom_timesteps` replaces this with `N-1` | Advanced **Iterations** | `/lm` and `/synth` `inference_steps`. Desktop writes the effective count, never 0. |
| `guidance_scale` | float | CFG | 0–15 stored; engine auto if ≤0 | **1.0** | Turbo warns if >1.0 and still runs | Unique Advanced **Guidance** | `guidance_scale`. 0 is omitted so the runner uses 1.0. |
| `shift` | float | flow-matching shift | runner 0 = auto → 3.0 | **omitted** | Continuous weights own 1–5. `custom_timesteps` also overrides it. | none | **Not sent.** Historical stored `shift` is stripped on persist and at the runner boundary. |
| `custom_timesteps` | string | CSV schedule | ≥2 strictly decreasing finite floats in `[0, 1]` | empty (unused) | Overrides steps and shift | Unique Advanced **Custom timesteps** | `custom_timesteps` when non-empty. Recommended: `0.97,0.76,0.615,0.5,0.395,0.28,0.18,0.085,0` |
| `lm_temperature` | float | temperature | UI 0.3–1.5; backend 0–3 | 0.85 | Text-to-music only; invented lyrics cap at 0.85 | Advanced **Variance** | `lm_temperature` |
| `lm_cfg_scale` | float | LM CFG | 0–10 | 2.0 | Text-to-music only | Unique Advanced **LM CFG** | `lm_cfg_scale` |
| `lm_top_p` | float | nucleus | (0, 1] | 0.9 | Text-to-music only | Advanced (staged, `#268`) | `lm_top_p` |
| `lm_top_k` | integer | tokens | ≥0; 0 disables | 0 | Text-to-music only | Advanced (staged, `#268`) | `lm_top_k` |
| `use_cot_caption` | bool | — | — | Engine true; Studio false | Inverse of `keep_caption` | Hidden `keep_caption` | `use_cot_caption` |
| `lm_mode` | enum | — | `generate`, `inspire`, `format` | `generate` | Optional LM planning | Not in Studio | `lm_mode` |
| `lm_model` | string | GGUF name | Catalog language files | Active LM | Required for text-to-music | Model picker | `lm_model` |
| `synth_model` | string | GGUF name | Five TURBO-CONTINUOUS files | Active synthesis | — | Model picker | `synth_model` |
| `caption` | string | UTF-8 | Combined style+prompt ≤ 8 KiB with lyrics | From Style/Prompt | — | Direct | `caption` |
| `lyrics` | string | UTF-8 | `[Instrumental]` for instrumental | Form lyrics | Forces `vocal_language=unknown` in ace-server | Direct | `lyrics` |
| `duration` | float | seconds | 10–600; 10–900 with opt-in | 90 (form) | Extended duration flag | Direct **Length** | `duration`. Engine auto 30 if 0. |
| `bpm` | integer | BPM | 0 = unset; else 51–200 form / 1–300 backend | 0 | Optional | Direct | `bpm` if >0 |
| `keyscale` | string | key name | Catalog keys or custom | unset | Advanced | Advanced **Key** | `keyscale` |
| `timesignature` | string | meter | `4`, `3`, `6`, `2` | unset | Advanced | Advanced **Time** | `timesignature` |
| `vocal_language` | string | ISO / English name | Picker codes | `en` for vocals | Prompt uses English names | Direct | `vocal_language` (spelled out on `/lm`) |
| `seed` | int64 | — | −1 random; DiT uses low 32 bits | −1 | `lm_seed` copied from low 32 bits | Advanced **Seed** | `seed`, `lm_seed` |
| `solver` | enum | — | `euler`, `sde`, `dpm3m`, `stork4` | `euler` | `stork_substeps` only with `stork4` | Advanced (staged, `#268`) | `solver` |
| `dcw_scaler` / `dcw_mode` | float / enum | DCW gain | scaler 0–2; mode `low`/`high`/`double`/`pix` | 0 / `low` | Optional | Advanced (staged, `#268`) | forwarded when set |
| `output_format` | enum | — | `wav16` in Studio | `wav16` | Desktop fixed | — | `output_format=wav16` |
| `peak_clip` | integer | percentile | Engine default 10; Studio 0 | 0 | Desktop fixed | — | `peak_clip=0` |
| `task_type` | enum | — | see Modes | `text2music` | Remix sets cover modes | Remix UI | `task_type` |
| `variants` | integer | jobs | 1–50 API / Studio 1–10 with a random seed | form prefs 2 | n/a | Versions | not a runner field |

LM applicability: `/lm` runs for text-to-music. Cover, cover-nofsq and lego skip the language model. `lm_*` and `use_cot_caption` then have no effect.

## Persistence and old jobs

- New jobs with `inference_steps` 0/missing store **8**.
- Old jobs that already stored 8 keep 8.
- Old jobs without `guidance_scale` restore UI default 1.0 without rewriting the saved JSON until a new enqueue.
- Stored `shift` is **removed** so a later repeat does not pin a discrete-turbo shift.
- A stored `custom_timesteps` string is restored as-is. When present, persist writes `inference_steps = N-1`.
- Form “Model default” restores 8 / 1.0 / empty schedule / LM CFG 2.0.

## Actual request

Studio text-to-music with a non-default 12-step TURBO-CONTINUOUS job posts `/lm` then `/synth` with:

```json
{
  "caption": "…",
  "lyrics": "…",
  "duration": 30.0,
  "seed": 42,
  "lm_seed": 42,
  "inference_steps": 12,
  "guidance_scale": 1.5,
  "lm_temperature": 0.65,
  "lm_cfg_scale": 2.5,
  "use_cot_caption": false,
  "peak_clip": 0,
  "output_format": "wav16",
  "lm_model": "acestep-5Hz-lm-0.6B-Q8_0.gguf",
  "synth_model": "acestep-v15-turbo-continuous-Q8_0.gguf",
  "task_type": "text2music",
  "solver": "euler"
}
```

`shift` is absent. Omitted `inference_steps` / `0` becomes 8. Omitted `guidance_scale` becomes 1.0. The published custom schedule keeps `custom_timesteps` and reports 8 executed steps.

## Regression

Editor fixture: **12** steps (not 8), `guidance_scale` **1.5**, `lm_temperature` **0.65**, `lm_cfg_scale` **2.5**, `use_cot_caption` false. `src-tauri/tests/ace_turbo_continuous.rs` checks `/lm` and `/synth` both receive `inference_steps: 12` and no `shift`. A second unit test sends the published 8-step `custom_timesteps` CSV and expects the payload to keep that schedule and report 8 executed steps. Frontend: `frontend/ace-turbo-continuous.test.tsx`.

## Shared-file wiring

#268 owns ACE transport. #287 owns editor/request/DB/catalog. Exact patches: `.cache/issue-258/272/`. Unique files are not registered in `lib.rs` until that patch is applied; the integration test compiles the module with `#[path]`.

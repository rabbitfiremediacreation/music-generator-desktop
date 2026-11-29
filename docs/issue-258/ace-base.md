# ACE-Step 1.5 BASE generation parameters

Issue [#268](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/268) for [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Family: `acestep-v15-base`.

## Pinned runner

| Field | Value |
| --- | --- |
| Source | https://github.com/ServeurpersoCom/acestep.cpp |
| `source_revision` | `b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253` |
| Engine label | `b7ba6d9-sandbox2-steps200` |
| Request schema | `src/request.h` / `request_init` in `src/request.cpp` |
| DiT autos | `ops_resolve_params` in `src/pipeline-synth-ops.cpp` |
| Desktop clamp | `scripts/desktop/patches/acestep-iterations.patch` raises the runner from 100 to 200 steps |

Precision variants share this contract: `BF16`, `Q4_K_M`, `Q5_K_M`, `Q6_K`, `Q8_0`. Catalog files `acestep-v15-base-*.gguf`. Shared VAE `vae-BF16.gguf`. Optional 5 Hz language models: `acestep-5Hz-lm-0.6B`, `1.7B`, `4B` (BF16/Q8_0, plus 4B Q5_K_M/Q6_K).

BASE is not turbo. Engine auto steps are 50 with shift 1.0. Turbo autos (8 steps, shift 3.0) do not apply.

## Modes

| Mode | LM | Notes |
| --- | --- | --- |
| `text2music` (Studio generate) | Optional pass | Studio plans with `/lm` by default. Skipping the LM or supplying audio codes goes directly to `/synth`. |
| Remix `cover` / `cover-nofsq` | Skipped | Cover strength defaults to 0.4 (close) or 0.2 (cover). The Audio Reference group also exposes the source blend in the initial noise. |
| Remix `repaint`, `extract`, `complete` | Skipped | Repaint accepts a time range and can extend either edge. Extract and Complete require a track and BASE or XL-BASE. |
| `lego` (generated stems) | Skipped | Hardcoded 50 steps, guidance 1.0, shift 1.0. |

`lm_mode` defaults to `generate`. CoT caption enrichment is `use_cot_caption` on `/lm`. The engine default is `true`. The app stores `use_cot_caption = !keep_caption`. Studio starts with the caption locked and offers a switch to let the model rewrite it.

## Parameter inventory

`UI` is the intended editor placement. Shared editor wiring is staged for #287 under `.cache/issue-258/268`. `Runner` is the JSON field posted to ace-server.

| Field | Type | Units | Bounds | Studio / catalog default | Engine auto if omitted | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `inference_steps` | integer | DiT steps | 1–200 | 80 (catalog / GPU policy). CPU session cap 30. Form preference fallback 30. | 0 → 50 | Advanced (IT) | `inference_steps` |
| `guidance_scale` | float | CFG | 0–20 | 1.0 | 0 → 1.0 | Advanced | `guidance_scale` |
| `shift` | float | flow-matching shift | 0–10 | 1.0 | 0 → 1.0 | Advanced | `shift` |
| `lm_temperature` | float | temperature | 0.3–1.5 in the form; 0–3 at enqueue | 0.85 | 0.85 | Advanced (VAR) | `lm_temperature` |
| `lm_cfg_scale` | float | LM CFG | 0–20 | 2.0 | 2.0 | Advanced | `lm_cfg_scale` |
| `lm_top_p` | float | nucleus | 0–1 | 0.9 | 0.9 | Advanced | `lm_top_p` |
| `lm_top_k` | integer | tokens | 0–1000 | 0 (disabled) | 0 | Advanced | `lm_top_k` |
| `use_cot_caption` | bool | — | — | App `false` (`keep_caption` true) | Engine `true` | Direct (caption lock) | `use_cot_caption` |
| `lm_seed` | integer | 32-bit | −1 or 0–2³²−1 | Low 32 bits of the song seed | Random if −1 | Language model. Independent random seeds are resolved when queued. | `lm_seed` |
| `seed` | integer | Philox | −1 or ≥0 | −1 random | Random | Advanced | `seed` |
| `duration` | float | seconds | 10–600, or 900 with opt-in | 90 | unset | Direct | `duration` |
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
| `output_format` | enum | — | wav16/wav24/wav32/mp3 | wav16 | mp3 | Output. Sectioned generation over 600 seconds uses WAV16. | `output_format` |
| `peak_clip` | integer | ppm | 0–999 | 0 (true peak) | 10 | Output for PCM WAV | `peak_clip` |
| `mp3_bitrate` | integer | kbit/s | MPEG-1 Layer III bitrates, 32–320 | 128 | 128 | Output for MP3 | `mp3_bitrate` |
| `latent_shift` / `latent_rescale` | float | latent bias / gain | finite float32 | 0 / 1 | 0 / 1 | Synthesis | `latent_shift`, `latent_rescale` |
| `audio_codes` | CSV | 5 Hz FSQ codes | up to 3000 IDs from 0 to 65534 | empty | empty | Language model. Can reuse a source song's codes. | `audio_codes` |
| `lm_negative_prompt` | string | — | 8 KiB of UTF-8 | empty | empty | Language model, used with LM CFG during audio-code planning | `lm_negative_prompt` |
| `lm_mode` | enum | — | `generate`, `inspire`, `format` | `generate` | `generate` | EngineFixed | `lm_mode` |

Dependencies: `custom_timesteps` replaces the DiT step count and shift. `stork_substeps` is only valid with `solver=stork4`. Text2music needs an LM file; remix and lego do not. CPU policy caps recommended Studio steps at 30 without changing the runner maximum.

## Actual runner values

Rust family transport lives in `src-tauri/src/engine/ace.rs` and is applied from `src-tauri/src/engine/generation.rs`. Nested `params.ace` overlays flat job fields. After `/lm`, synthesis controls are restored so language-model metadata cannot drop an explicit DiT value.

| Control | What the runner receives today |
| --- | --- |
| `inference_steps` | `effective_steps`: 0 → 50 on BASE, otherwise min(requested, 200). Desktop probe: 0→50, 120→120, 200→200, 201→200. |
| `shift` | Omitted → 1.0 on BASE. Explicit 2.5 is posted to `/lm` and `/synth` (see `src-tauri/tests/ace_base.rs`). |
| `guidance_scale` | Omitted → 1.0. BASE does not clamp values above 1.0 (turbo only warns). |
| `lm_temperature` | Posted when set. Invented lyrics still cap at 0.85 in `generation.rs`. |
| `use_cot_caption` | Posted from stored `!keep_caption`. Engine would enrich the caption if this were omitted. |

Legacy songs without these fields keep previous behaviour: 0 steps → 50, omitted shift/guidance → engine autos, omitted LM extras → ace-server `request_init` defaults.

## Tests

- `src-tauri/src/engine/ace.rs` unit tests: BASE descriptor, omitted autos, nested overlay/restore, rejection of invalid combinations.
- `src-tauri/tests/ace_base.rs`: non-default 120 steps, shift 2.5, guidance 1.8, LM CFG 3.0 through `EngineClient::generate` against a mock ace-server.
- `frontend/ace-base.test.ts`: BASE descriptor and nested `ace.shift`.

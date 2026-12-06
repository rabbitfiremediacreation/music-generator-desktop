# Stable Audio 3 Small Music generation parameters

Issue [#281](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/281) for [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Family adapter: `src-tauri/src/engine/stable_audio.rs`. Medium is [#282](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/282). Small SFX is [#292](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/292). Shared editor, request, catalog and DB wiring is owned by [#287](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/287); the Small Music catalog/editor patch is staged at `.cache/issue-258/281`.

## Pinned revisions

| Layer | Pin | Source |
| --- | --- | --- |
| audio.cpp 0.9.5 C SDK | `61c7838baf1f7f34769b5b7bd369c0d78edf9535` | Catalog `runtime.revision`; launcher `engine/providers/audio.cpp/audiocpp_cli` |
| Model spec | bundled `model_specs/stable_audio.json` | Same runtime tree |
| Small Music Safetensors | `8bdfb53c6b0fbc62113cd571fd37373efe15fa14` | [stabilityai/stable-audio-3-small-music](https://huggingface.co/stabilityai/stable-audio-3-small-music/tree/8bdfb53c6b0fbc62113cd571fd37373efe15fa14) |
| Small Music GGUF | `33120a4cfdf0d56786db934a03a093d4675de938` | [audio-cpp/audio.cpp-gguf](https://huggingface.co/audio-cpp/audio.cpp-gguf/tree/33120a4cfdf0d56786db934a03a093d4675de938/Stable-Audio-3-Small-Music-GGUF) |
| Optimized reference (not loaded) | `30cb2644da54bfa63275d1bc7f1fa67fc718680f` | Listed in the catalog; importer does not resolve it |

Precision does not change the generation contract. The adapter always passes the verified checkpoint path (`model.safetensors` or the pinned `.gguf`).

## Precisions and profiles

| Catalog `synthesis` | Format | Precision | Duration | Seed | Acquisition |
| --- | --- | --- | ---: | ---: | --- |
| `stable-audio-3-small-music` | Safetensors + T5Gemma | native | 5–120 s | 0–2,147,483,647 | manual |
| `stable-audio-3-small-music-q8_0` | GGUF | Q8_0 | 5–120 s | 0–2,147,483,647 | manual |
| `stable-audio-3-small-music-f16` | GGUF | F16 | 5–120 s | 0–2,147,483,647 | manual |

All three profiles use Metal on macOS aarch64, `max_variants` 1 for a fixed seed, prompt + instrumental only, `advanced` false, `reference_audio` false, `lyrics` false. Session option `stable_audio.mem_saver=true` is hardcoded.

## Modes

| Mode | Desktop today | Runner |
| --- | --- | --- |
| Music text-to-audio | Wired | `--text` prefixed with `TrackType: Music, VocalType: Instrumental, ` |
| Sound effects | Not this family | Small SFX (#292) omits the music prefix |
| Audio-to-audio `init_audio` | Adapter forwards; no editor | `--audio` + `audio_input_kind=init_audio` |
| Inpaint `inpaint_audio` | Adapter forwards; no editor | `--audio` + masks `inpaint_mask_start_sec` / `inpaint_mask_end_sec` |
| Vocals | Not offered | Prompt is forced instrumental; lyrics are rejected at admission |

The spec lists `batch_size` (default 1). The catalog allows one variant. The adapter rejects any other batch size.

## Parameter inventory

`UI` is the intended editor placement for #287. `Request` is the audio.cpp CLI token. Omitted or zero `inference_steps` and omitted `cfg_scale` / `guidance_scale` keep the pinned runner defaults so old jobs stay at 8 steps and CFG 1.

| Field | Type | Unit | Constraints | Default | Dependency | UI | Request |
| --- | --- | --- | --- | ---: | --- | --- | --- |
| `duration` | float | seconds | 5–120. Adapter ignores the 900 s extended-duration opt-in. | none; required | music and edit | Direct | `--request-option duration_sec=` (spec default 120 if omitted at the CLI) |
| `seed` | integer | — | 0–2,147,483,647 after enqueue. `-1` is resolved in the DB before the adapter. | random at enqueue | all modes | Direct | `--seed` |
| `inference_steps` | integer | diffusion steps | 1–200 | **8** | all modes | Advanced | `--request-option num_inference_steps=` (`num_inference_steps` alias accepted) |
| `cfg_scale` | float | CFG | 0–20 | **1** | all modes | Advanced | `--request-option guidance_scale=` (`guidance_scale` alias accepted) |
| `apg_scale` | float | APG | finite | 1 (omitted) | all modes | Advanced | `--request-option apg_scale=` |
| `sampler_mode` | enum | — | `pingpong`, `euler` | omitted (runner choice) | all modes | Advanced | `--request-option sampler_mode=` |
| `negative_prompt` | string | — | no NUL; `\|` becomes `,` (batch separator) | omitted | CFG ≠ 1 is when the runner uses it | Advanced | `--request-option negative_prompt=` |
| `caption` / prompt | string | — | required, no NUL, ≤ 8 KiB with style | none | music | Direct | `--text` after the instrumental prefix |
| `audio_input` | path | — | required for edit modes | omitted | `init_audio` / `inpaint_audio` | Direct once #287 wires reference audio | `--audio` |
| `audio_input_kind` | enum | — | `init_audio`, `inpaint_audio` | `init_audio` when `--audio` is set | requires `audio_input` | Direct | `--request-option audio_input_kind=` |
| `init_noise_level` | float | strength | 0–1 | 1 | requires `audio_input` | Advanced | `--request-option init_noise_level=` |
| `inpaint_mask_start_sec` | string | seconds CSV | required for inpaint | omitted | `audio_input_kind=inpaint_audio` | Advanced | `--request-option inpaint_mask_start_sec=` |
| `inpaint_mask_end_sec` | string | seconds CSV | required for inpaint | omitted | `audio_input_kind=inpaint_audio` | Advanced | `--request-option inpaint_mask_end_sec=` |
| `duration_padding_sec` | float | seconds | ≥ 0 | 6 (omitted) | decode | EngineFixed | `--request-option duration_padding_sec=` |
| `truncate_output_to_duration` | bool | — | — | true (omitted) | decode; QA WAVs match the request | EngineFixed | `--request-option truncate_output_to_duration=` |
| `chunked_decode` | bool | — | — | true (omitted) | decode | EngineFixed | `--request-option chunked_decode=` |
| `stable_audio.mem_saver` | bool | — | — | **true** (hardcoded) | session | EngineFixed | `--session-option stable_audio.mem_saver=true` |
| `weight_type` | enum | — | native / GGUF from the file | native | load | EngineFixed | omitted; file format selects weights |
| `max_batch` | integer | — | 1 | 1 | session | EngineFixed | omitted |

Do not feed Small Music through `generation_limits::effective_steps`. That helper defaults ACE-Step non-turbo jobs to 50 steps. Small Music’s pinned runner default is 8.

## Actual runner values

| Control | What the runner receives today |
| --- | --- |
| `duration_sec` | Requested duration in 5–120 s. 12.5 is forwarded as `duration_sec=12.5`. |
| `num_inference_steps` | Always forwarded. 0 / omitted → 8. Explicit 16 → `num_inference_steps=16`. |
| `guidance_scale` | Always forwarded. Omitted → 1. Explicit 2.5 → `guidance_scale=2.5`. |
| `--seed` | Resolved nonnegative seed from the saved job. |
| `--text` | Instrumental music prefix plus the caption. Pipes in the caption become commas. |
| `--audio` | Only when `audio_input` is a path. Tokens from `reference_audio` are not resolved here. |
| Metadata | `effective_inference_steps`, `inference_steps`, `cfg_scale`, and `guidance_scale` are written on the result. |

Legacy songs without these fields keep previous behaviour: 8 steps, CFG 1, no audio input, mem_saver on.

## Tests

`src-tauri/src/engine/stable_audio.rs` covers default argv, a changed 16-step / 2.5 CFG request, every Small Music precision, init/inpaint forwarding, duration/seed bounds, and the SFX prompt prefix used by the shared family adapter.

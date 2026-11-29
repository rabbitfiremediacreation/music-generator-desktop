# Stable Audio 3 Small SFX generation parameters

Issue [#292](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/292) for [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Family: `stable-audio-3-small-sfx`.

## Pinned runner

| Field | Value |
| --- | --- |
| Runtime | audio.cpp 0.9.5 C SDK, launcher `engine/providers/audio.cpp/audiocpp_cli` |
| `source_revision` | `61c7838baf1f7f34769b5b7bd369c0d78edf9535` |
| Model spec | bundled `model_specs/stable_audio.json` |
| Checkpoint | `stabilityai/stable-audio-3-small-sfx` @ `05ca3857881c94a2b84026b1111c537d78f5f9f0` |
| GGUF packages | `audio-cpp/audio.cpp-gguf` @ `33120a4cfdf0d56786db934a03a093d4675de938` |
| Platform | macOS arm64 Metal, 64 GiB unified memory |
| Acquisition | manual import of the listed GGUF |

Precision variants share this contract: `Q8_0`, `F16`. Catalog files `stable-audio-3-small-sfx/stable-audio-3-small-sfx-{q8_0,f16}.gguf`. The desktop catalog does not offer the safetensors SFX package.

Shared Stable Audio argv construction lives in `src-tauri/src/engine/stable_audio.rs` (#281). SFX-specific defaults, constraints and the runner-boundary regression live in `src-tauri/src/stable_small_sfx.rs`. Shared editor/request/catalog/DB belong to #287; wiring is staged under `.cache/issue-258/292`.

## Modes

| Mode | Studio | Notes |
| --- | --- | --- |
| `sfx` / `prompt_generation` | Yes | Raw prompt, no `TrackType: Music` prefix. Offline only. |
| `music` | No | Small Music / Medium (#281 / #282). |
| `edit` (`init_audio`, `inpaint_audio`) | No | Spec lists these, but Small SFX Studio generation does not take an audio input. |

Sampler modes for this SFX path: `pingpong` (studio default) and `euler`. Output is stereo PCM16 WAV. Session option `stable_audio.mem_saver=true` is engine-fixed.

## Parameter inventory

`UI` is the intended editor placement. Shared editor wiring is staged for #287 under `.cache/issue-258/292`. `Runner` is the audio.cpp `--request-option` / `--seed` / `--text` field.

| Field | Type | Units | Bounds | Studio / catalog default | Engine auto if omitted | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `duration` | float | seconds | 5–10 | 8 (model reset). Unwired Studio clamps the shared 90 s preference to 10. | spec `duration_sec` default 120 is invalid for SFX and must not be used | Direct | `duration_sec` |
| `seed` | integer | sampling seed | −1 random, else 0–2,147,483,647 | −1 | omitted → runner chooses a random seed; Studio always stores a resolved seed | Direct | `--seed` |
| `inference_steps` | integer | diffusion steps | 1–200 | 8 | 0 / omitted → 8 | Advanced (SFX extras) | `num_inference_steps` |
| `cfg_scale` / `guidance_scale` | float | CFG | 0–15 | 1.0 | omitted → 1 | Advanced (SFX extras) | `guidance_scale` |
| `sampler_mode` | enum | — | `pingpong`, `euler` | `pingpong` | spec lists no default; SFX always forwards `pingpong` | Advanced (SFX extras) | `sampler_mode` |
| `caption` / prompt | string | SFX description | non-empty, no NUL; `\|` rewritten to `,` | empty | required | Direct | `--text` (raw, not Music-prefixed) |
| `apg_scale` | float | APG | unspecified in spec | 1 | 1 | EngineFixed | omitted (runner default) |
| `duration_padding_sec` | float | seconds | ≥0 | 6 | 6 | EngineFixed | omitted |
| `truncate_output_to_duration` | bool | — | — | true | true | EngineFixed | omitted |
| `chunked_decode` | bool | — | — | true | true | EngineFixed | omitted |
| `batch_size` | integer | prompts | 1 | 1 | 1 | EngineFixed | rejected if not 1 |
| `negative_prompt` | string | — | — | empty | empty | owned by #298 | not forwarded here |
| `audio_input*` / `init_noise_level` | — | — | — | — | — | unsupported for SFX | rejected |
| `mem_saver` | bool | session | — | true | spec default false | EngineFixed | `--session-option stable_audio.mem_saver=true` |

Dependencies: duration is independent of steps and guidance. Sampler is independent of CFG. Seed −1 is resolved at enqueue (shared DB). Extended-duration override does not apply (`max_duration` 10 < 30). Lyrics, BPM, key, timesig and LM temperature are not SFX controls.

Old jobs without `inference_steps` / `cfg_scale` / `sampler_mode` load the engine autos above (8 / 1 / pingpong) and keep their stored duration and seed.

## Actual request

Unique `runner_arguments` always sends duration, steps, guidance, sampler, seed, raw `--text` and `mem_saver` for SFX. Non-default regression (editor → stored params → argv):

| Control | Editor | Stored | `--request-option` / flag |
| --- | ---: | ---: | --- |
| duration | 7 s | 7 | `duration_sec=7` |
| steps | 12 | 12 | `num_inference_steps=12` |
| guidance | 4.5 | `cfg_scale` 4.5 | `guidance_scale=4.5` |
| sampler | euler | `euler` | `sampler_mode=euler` |
| seed | 42 | 42 | `--seed 42` |
| prompt | oncoming train… | caption | `--text` without Music prefix |

## Tests

- `src-tauri/tests/stable_small_sfx.rs` — catalog pins, defaults, validation, non-default argv.
- `frontend/stable-small-sfx.test.tsx` — editor mapping, restore, model-default reset.

## Shared wiring

See [`.cache/issue-258/292/WIRING.md`](../../.cache/issue-258/292/WIRING.md). Do not edit `src-tauri/src/engine/stable_audio.rs` from this issue; #281 owns it.

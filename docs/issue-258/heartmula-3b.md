# HeartMuLa 3B generation parameters

Issue [#280](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/280) for [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). The earlier `heartmula-oss-3b` checkpoints share the [Happy New Year Studio controls and audio.cpp mapping](heartmula-hny.md).

## Pinned runtime

| Layer | Pin | Source |
| --- | --- | --- |
| audio.cpp | v0.9.5 / `61c7838baf1f7f34769b5b7bd369c0d78edf9535` | `models/audio-cpp-runtime.json`, catalog `runtime.revision` |
| Family spec | `model_specs/heartmula.json` (9,556 bytes, SHA-256 `0029cb67e67695a9e62db938d95a0269979b6d1e9a156c30a2d1de8d456cf123`) | Bundled with the launcher |
| GGUF packages | `33120a4cfdf0d56786db934a03a093d4675de938` | [audio-cpp/audio.cpp-gguf](https://huggingface.co/audio-cpp/audio.cpp-gguf/tree/33120a4cfdf0d56786db934a03a093d4675de938/HeartMuLa-GGUF) |
| Base checkpoint | `HeartMuLa/HeartMuLa-oss-3B` @ `08d8474addce81ccee5f7d3a67a639bfc1f3bce3` | Catalog `heartmula-base` |
| Codec | `HeartMuLa/HeartCodec-oss-20260123` @ `58ec14fd02a123316e4fdaa9fe49fa7a902d1a6f` | Embedded in each GGUF |
| Tokenizer / gen config | `HeartMuLa/HeartMuLaGen` @ `6f76e891c10ef8ae50fa6f2fb48fab783f3ce1d7` | Embedded in each GGUF |

The launcher is `engine/providers/audio.cpp/audiocpp_cli`. Request options are `--request-option key=value`. Session options are `--session-option heartmula.key=value`. `--seed` sets the request seed. GGUF packages do not pass `--model-spec-override`.

There is no F32 Safetensors profile for this earlier checkpoint. Happy New Year original files are [#279](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/279).

## Precisions

| Synthesis | Precision | File | Bytes | SHA-256 | Catalog RAM | UI |
| --- | --- | --- | ---: | --- | ---: | --- |
| `heartmula-oss-3b-q8_0` | Q8_0 | `heartmula-gguf/HeartMuLa-oss-3B-Q8_0.gguf` | 7,659,762,592 | `5c3e42171ec012ba7420e3841e2a36e68e36177863b5e76793393afecd10cfbd` | 15 GiB | Expert |
| `heartmula-oss-3b-f16` | F16 | `heartmula-gguf/HeartMuLa-oss-3B-F16.gguf` | 11,204,759,552 | `77d47b5c4ffd93ac839c95761c881dac7f0732ef144ea74ab1e7d4bbb9c1fdf3` | 19 GiB | Expert |

Both profiles use Metal on macOS aarch64 with at least 24 GiB (Q8_0) or 32 GiB (F16) unified memory and share the lyrics contract. Vocal generation requires lyrics. The experimental instrumental mode sends section tags and appends `instrumental` to the style tags. See the [lyrics guide and test results](lyrics.md#heartmula-instrumentaltest).

## Modes

The Studio uses comma-separated style tags and requires lyrics in vocal mode. Experimental instrumental mode supplies its own section tags. Section-by-section generation splits lyrics into bounded requests using the Studio duration budget of 5–240 s. [Lyrics and instrumental test](lyrics.md#heartmula-instrumentaltest)

## Parameter inventory

The shared editor displays HeartMuLa controls directly under Advanced. The nested job JSON is `params.heartmula`.

| Field | Type | Units | Bounds | Studio / catalog default | Engine auto if omitted | UI | Actual value |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `lyrics` | string | text | required, with tags ≤ 8 KiB, no NUL | empty | none (required) | Direct | `--lyrics` |
| `style` → `tags` | string | comma tags | ≥ 1 non-empty tag | empty | none (required) | Direct (Stil-Tags) | `--request-option tags=` |
| `duration` → `duration_sec` | float | seconds | 5–240; legacy saved jobs 5–30 | form / 240 max | spec 120 if the app omitted it; the app always sends the form value | Direct (Länge) | `--request-option duration_sec=` |
| `seed` | uint32 | n/a | −1 random, else 0–2³²−1 | −1 | spec 1234; the app always sends the resolved song seed | Direct | `--seed` |
| `heartmula.temperature` | float | sampling T | > 0 | 1.0 | 1.0 | Family | `--request-option temperature=` |
| `heartmula.top_k` | int | tokens | ≥ 1; runner also caps at the audio vocabulary | 50 | 50 | Family | `--request-option top_k=` |
| `heartmula.guidance_scale` | float | MuLa CFG | > 0 | 1.5 | 1.5 | Family | `--request-option guidance_scale=` |
| `heartmula.num_inference_steps` | int | codec flow steps | ≥ 1 (Studio 1–200) | 10 | 10 | Family Advanced | `--request-option num_inference_steps=` |
| `heartmula.codec_guidance_scale` | float | codec CFG | > 0 | 1.25 | 1.25 | Family Advanced | `--request-option codec_guidance_scale=` |
| `heartmula.codec_duration_sec` | float | codec chunk s | > 0 | 29.76 | 29.76 | Family Advanced | `--request-option codec_duration_sec=` |
| `heartmula.infinite_mode` | bool | — | — | false | false | Family Advanced | `--request-option infinite_mode=` |
| `heartmula.text_chunk_size` | int | characters | ≥ 1 | 4096 | 4096 | Family Advanced (infinite only) | sent only when `infinite_mode=true` |
| `heartmula.infinite_chunk_audio_duration_ms` | int | milliseconds | ≥ 1 | 240000 | 240000 | Family Advanced (infinite only) | sent only when `infinite_mode=true` |
| `heartmula.mem_saver` | bool | session | — | **true** (app) | spec **false** | Memory | `--session-option heartmula.mem_saver=` |
| `weight_type` / `generator_weight_type` / `codec_weight_type` | enum | storage | spec preset `weight_type_full` | native | native | SessionFixed (not in editor) | omitted; GGUF precision is the package |
| `*_weight_context_mb` / `*_graph_arena_mb` | int | MiB | ≥ 1 | spec defaults 32–2048 | spec defaults | SessionFixed (not in editor) | omitted |

Dependencies: `text_chunk_size` and `infinite_chunk_audio_duration_ms` apply only in infinite mode. Tags and lyrics are required together. Duration cannot be extended past 240 s (`supports_extended_duration` is true in the shared helper, but this family has not opted into 900 s). Session memory/arena options affect load, not the song form.

The memory saver defaults to on for HeartMuLa jobs, including legacy rows. Turning it off retains more cached computation data across stages. Weight-type and arena sizes use audio.cpp defaults.

## Actual runner values

Shared transport is `src-tauri/src/engine/heartmula/request.rs`. 3B always launches a GGUF path from `model_package` and never directory mode.

| Control | What the runner receives today |
| --- | --- |
| `tags`, `duration_sec`, `lyrics`, `seed` | Always sent from the job. |
| Sampling / codec / infinite | Effective values after filling spec defaults. A stored `temperature: 0.8` becomes `--request-option temperature=0.8` on both Q8_0 and F16. |
| `mem_saver` | Always `true` unless an explicit `heartmula.mem_saver` override is stored. |
| `--model-spec-override` | Never for 3B GGUF packages. |

Legacy songs without `params.heartmula` keep previous behaviour: spec sampling defaults, `mem_saver=true`, form duration and seed. Retry still accepts jobs saved with `capabilities.max_duration: 30` when duration ≤ 30.

## Tests

- `src-tauri/src/engine/heartmula_3b.rs`: both packages on the pinned runtime; temperature 0.8 at the launcher; omitted sampling → defaults; persist keeps 0.8; 30 s legacy retry.
- `frontend/heartmula-3b.test.tsx`: both precisions, editor mapping, restore, model-change compatibility, Temperature control.

Studio tests cover saving the sampling, codec, section, and memory options on regular 3B and Happy New Year.

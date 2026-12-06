# HeartMuLa 3B Happy New Year — generation parameter inventory (#279)

Pinned runtime: **audio.cpp v0.9.5**, revision [`61c7838baf1f7f34769b5b7bd369c0d78edf9535`](https://github.com/0xShug0/audio.cpp/releases/tag/v0.9.5). Bundled spec [`model_specs/heartmula.json`](../../src-tauri/resources/engine/providers/audio.cpp/model_specs/heartmula.json) (9 556 bytes, SHA-256 `0029cb67e67695a9e62db938d95a0269979b6d1e9a156c30a2d1de8d456cf123`). Launcher: `engine/providers/audio.cpp/audiocpp_cli`. Backend on the released desktop profile: Metal, macOS aarch64, 64 GiB unified memory.

This inventory covers the Happy New Year profiles only. The earlier 3B GGUFs are #280. They share the same runner in [`src-tauri/src/engine/heartmula/`](../../src-tauri/src/engine/heartmula/).

## Profiles and precision

| Catalog `synthesis` | Precision | Package | Expert | Estimated RAM | Model path passed to audio.cpp |
| --- | --- | --- | --- | ---: | --- |
| `heartmula-oss-3b-hny` | F32 Safetensors | 12 files under `heartmula/` (MuLa + HeartCodec + tokenizer + `gen_config.json`) | no | 30 GiB | directory `heartmula/` plus `--model-spec-override model_specs` |
| `heartmula-oss-3b-hny-q8_0` | Q8_0 GGUF | `heartmula-gguf/HeartMuLa-oss-3B-HNY-Q8_0.gguf` | yes | 15 GiB | the GGUF file; no spec override (bundle carries tokenizer and codec) |

The catalog sets 5–240 seconds, one variant with a fixed seed and a maximum seed of 4 294 967 295. Both profiles offer lyrics and experimental instrumental generation. That mode passes section tags as lyrics and adds `instrumental` to the style tags. See the [lyrics guide and test results](lyrics.md#heartmula-instrumentaltest).

Upstream pins: HeartMuLa HNY `41d4faafc5bde6990bf8505daa70840fb3c4a3e7`, HeartCodec `58ec14fd02a123316e4fdaa9fe49fa7a902d1a6f`, HeartMuLaGen `6f76e891c10ef8ae50fa6f2fb48fab783f3ce1d7`. Q8_0 GGUF: MindMuse `b5e55eac99ff25f01608be9d2d978c00a2e8bf63`.

All four HeartMuLa profiles show their music sampling, HeartCodec, section-by-section generation, and memory controls directly under Advanced in Studio. Quantization is chosen with the model package. [Pinned audio.cpp options](https://github.com/0xShug0/audio.cpp/blob/61c7838baf1f7f34769b5b7bd369c0d78edf9535/docs/music_generation.md#heartmula)

## Job request parameters

Values in **Runner** are the `--request-option key=value` tokens, except lyrics (`--lyrics`) and seed (`--seed`). Job JSON lives under `params.heartmula` for sampling fields. Absent `heartmula` (legacy rows) restores the defaults below.

| Field | Type | Unit | Bounds | Default | Dependencies | UI today | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `lyrics` | string | UTF-8 text | required for vocals, no NUL (admission 8 KiB with style) | none | experimental mode supplies section tags | Lyrics | `--lyrics` |
| `style` → `tags` | string | comma-separated tags | ≥1 non-empty tag | none | not a free-text prompt | Stil-Tags | `tags=` |
| `duration` → `duration_sec` | float | seconds | catalog 5…240; spec `> 0` when set | spec 120; app stores the form value | — | Länge | `duration_sec=` |
| `seed` | int | — | 0…`u32::MAX`, or −1 then resolved at enqueue | spec 1234; app −1 → random `u32` | — | Seed | `--seed` |
| `heartmula.temperature` | float | sampling temperature | `> 0`, finite | **1.0** | audio-token sampler | Music sampling | `temperature=` |
| `heartmula.top_k` | int | count | `≥ 1`; active audio vocabulary caps the value | **50** | audio-token sampler | Music sampling | `top_k=` |
| `heartmula.guidance_scale` | float | MuLa CFG | `> 0`, finite | **1.5** | MuLa generator | Music sampling | `guidance_scale=` |
| `heartmula.codec_duration_sec` | float | seconds | `> 0`, finite | **29.76** | codec detokenization block | HeartCodec | `codec_duration_sec=` |
| `heartmula.num_inference_steps` | int | codec flow steps | 1–200 in Studio | **10** | codec flow solver | HeartCodec | `num_inference_steps=` |
| `heartmula.codec_guidance_scale` | float | codec CFG | `> 0`, finite | **1.25** | codec | HeartCodec | `codec_guidance_scale=` |
| `heartmula.infinite_mode` | bool | — | — | **false** | split lyrics and render sections separately | Section-by-section generation | `infinite_mode=` |
| `heartmula.text_chunk_size` | int | characters | `≥ 1` | **4096** | section mode | Section-by-section generation | `text_chunk_size=` |
| `heartmula.infinite_chunk_audio_duration_ms` | int | milliseconds | `≥ 1` | **240000** (240 s) | section mode | Section-by-section generation, displayed in seconds | `infinite_chunk_audio_duration_ms=` |

Section mode apportions the overall duration budget across separately generated lyric chunks. Its audio limit controls each generated section. The HeartCodec block duration controls a later decoding stage. [Pinned session implementation](https://github.com/0xShug0/audio.cpp/blob/61c7838baf1f7f34769b5b7bd369c0d78edf9535/src/models/heartmula/session.cpp)

## Session / start settings

The adapter forwards `mem_saver` from the Studio memory switch. The remaining options are runtime memory and weight-storage controls.

| Field | Type | Unit | Bounds | Spec default | App effective | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `mem_saver` | bool | — | — | **false** | **true** by default | Memory | `--session-option heartmula.mem_saver=` |
| `weight_type` | enum `weight_type_full` | — | spec preset | `native` | omitted (runtime default) | none | `heartmula.weight_type=` |
| `generator_weight_type` | enum | — | spec preset | inherit `weight_type` else `native` | omitted | none | `heartmula.generator_weight_type=` |
| `codec_weight_type` | enum | — | spec preset | inherit `weight_type` else `native` | omitted | none | `heartmula.codec_weight_type=` |
| `generator_weight_context_mb` | int | MiB | `≥ 1` | 32 | omitted | none | `heartmula.generator_weight_context_mb=` |
| `codec_weight_context_mb` | int | MiB | `≥ 1` | 32 | omitted | none | `heartmula.codec_weight_context_mb=` |
| `generator_constant_context_mb` | int | MiB | `≥ 1` | 256 | omitted | none | `heartmula.generator_constant_context_mb=` |
| `backbone_prefill_graph_arena_mb` | int | MiB | `≥ 1` | 1536 | omitted | none | `heartmula.backbone_prefill_graph_arena_mb=` |
| `backbone_step_graph_arena_mb` | int | MiB | `≥ 1` | 1536 | omitted | none | `heartmula.backbone_step_graph_arena_mb=` |
| `decoder_prefill_graph_arena_mb` | int | MiB | `≥ 1` | 512 | omitted | none | `heartmula.decoder_prefill_graph_arena_mb=` |
| `decoder_step_graph_arena_mb` | int | MiB | `≥ 1` | 512 | omitted | none | `heartmula.decoder_step_graph_arena_mb=` |
| `frame_embedding_graph_arena_mb` | int | MiB | `≥ 1` | 512 | omitted | none | `heartmula.frame_embedding_graph_arena_mb=` |
| `flow_estimator_graph_arena_mb` | int | MiB | `≥ 1` | 2048 | omitted | none | `heartmula.flow_estimator_graph_arena_mb=` |
| `conditioning_graph_arena_mb` | int | MiB | `≥ 1` | 512 | omitted | none | `heartmula.conditioning_graph_arena_mb=` |
| `scalar_decoder_graph_arena_mb` | int | MiB | `≥ 1` | 1536 | omitted | none | `heartmula.scalar_decoder_graph_arena_mb=` |

Do not treat ACE `inference_steps` / `lm_temperature` / `guidance_scale` as HeartMuLa fields. Codec steps default to 10, not ACE 50. `lm_temperature` is not the HeartMuLa audio-token temperature.

## Legacy jobs

Rows enqueued before this change have no `params.heartmula` and store `inference_steps: 0`. The runner fills the table defaults, including `mem_saver=true`. A retry of those rows must not invent ACE advanced controls.

Enqueue stores the effective values in `params.heartmula`. It omits the section limits when section mode is off. The result records the effective runtime options in `result_meta.heartmula`.

The shared `generate` adapter in this module launches every HeartMuLa profile, including the earlier 3B GGUFs. Effective request options are always forwarded for HNY. #280 keeps a separate omit-defaults helper for its own tests.

## Non-default tracer

`params.heartmula.temperature = 0.7` becomes `--request-option temperature=0.7` for both HNY F32 (directory + spec override) and HNY Q8_0 (GGUF path). Tests: `engine::heartmula::request::tests::a_non_default_temperature_reaches_the_runner_for_both_hny_precisions` and `engine::heartmula::tests::hny_profiles_share_the_pinned_runtime_and_pass_overrides`.

On Metal, HNY Q8_0 rendered a stereo PCM16 WAV with temperature 0.8, Top-k 64, MuLa CFG 1.8, 14 codec steps, codec CFG 1.4, codec block duration 15.36 s, and memory saver off. The runner split the text into four parts with a 60-character budget and rendered three audio sections. The 12-second budget produced 12.08 s of audio at the 80 ms frame boundary.

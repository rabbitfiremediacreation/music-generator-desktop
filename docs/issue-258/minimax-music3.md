# MiniMax-Music3 generation parameters

Inventory for [GitHub #283](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/283) inside [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Values are taken from the pinned `audio.cpp` MiniMax family docs and the desktop adapter.

## Pinned runtime

| Item | Value |
| --- | --- |
| Runtime | audio.cpp CLI (`audiocpp_cli`) |
| Tag | v0.9.4 |
| Revision | `f7ac446fb75e594a6913c846bea6c85b637f6ac0` |
| Family / task / mode | `minimax_music3` / `gen` / `offline` only |
| Catalog precision | `q4-0-q8-0-q4-0` (language Q4_0, RVQ Q8_0, flow Q4_0) |
| GGUF package | `audio-cpp/MiniMax-Music3-GGUF` @ `46fe77f8bb395ccdbe797d784225f7b84866e7ce` |
| Official weights | `MiniMaxAI/MiniMax-Music3` @ `1b525ccb685ae809f33027c51c351eeb5833cf72` |
| Catalog duration | 10–300 s (900 s with the shared extended-duration override) |
| Runner duration | `duration_sec` ≥ 0.1, CLI default 20 s (AR frame budget, not a hard WAV cap) |
| Release | Held: empty `platforms`, `acquisition: manual`, license + offline CUDA gates. Browser preview may still list the profile. |
| Packaged engine | MiniMax is **not** in the signed audio.cpp launcher inventory. Native jobs still call `engine/minimax-music3/audiocpp_cli`. |

Other component GGUFs (Q8_0 / Q4_K depth, `weight_type`) exist upstream. This app catalogs only the balanced mix above. Do not combine `weight_type` with component GGUF selection for the same stage.

## Job request values

Adapter JSON lives under `params.minimax`. Missing keys preserve the CLI defaults for old jobs. The runner receives `--text`, request options, session GGUF pins, the WAV format, and `--metrics` in offline mode.

| Field | Type | Units | Limits | Default | Dependencies | UI | Actual request value |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `caption` / prompt | string | structured description | non-empty, no NUL; caption+lyrics ≤ 8 KiB | required | lyrics | Direct: structured prompt | `--text <caption>` (leading space if it starts with `--`) |
| `lyrics` | string | lyrics with `[Verse]` / `[Chorus]` tags | required for vocal songs, no NUL | user-supplied in vocal mode | optional experimental instrumental mode | Direct: lyrics mode and text | `--request-option lyrics=…` |
| `duration` | float | seconds, AR frame budget | catalog 10–300; runner ≥ 0.1 | form 90; CLI 20 | extended-duration override | Direct: duration slider | `--request-option duration_sec=<n>` |
| `seed` | integer | u32 | 0–4294967295 or −1 (random at enqueue) | −1 → resolved u32 | Studio queues up to 10 jobs with a random seed | Direct: seed | `--request-option seed=<u32>` |
| `num_inference_steps` | integer | flow Euler steps / chunk | 1–200 (app); runner min 1, no published max | 30 | none | Advanced | `--request-option num_inference_steps=<n>` when set |
| `guidance_scale` | float | flow CFG (`uncond + scale * (cond − uncond)`) | `> 0` and ≤ 20 (app); runner rejects 0 | 1.7 | none | Advanced | `--request-option guidance_scale=<n>` when set |
| `ar_guidance_scale` | float | AR semantic/depth CFG | same as `guidance_scale` | 1.5 | none | Advanced | `--request-option ar_guidance_scale=<n>` when set |
| `top_k` | integer | semantic + residual sampling | 1–4096 (app); runner min 1 | 50 | none | Advanced | `--request-option top_k=<n>` when set |
| `flow_uncond_interval` | integer | evaluate uncond CFG every N steps | 0–200; ≤ 1 disables reuse | 1 | `num_inference_steps` | Advanced | `--request-option flow_uncond_interval=<n>` when set |
| `flow_uncond_warmup` | integer | both CFG branches before reuse | 0–200; 0 skips warmup | 2 | `flow_uncond_interval` | Advanced | `--request-option flow_uncond_warmup=<n>` when set |
| `flow_chunk_hop_frames` | integer | AR frames (~25/s) | 0–16384; 0 uses checkpoint; positive capped at chunk size | 0 | none | Advanced | `--request-option flow_chunk_hop_frames=<n>` when set |
| `output_format` | enum | WAV samples | `wav16`, `wav24`, `wav32` | `wav16` | none | Advanced | `--out-format` with `pcm16`, `pcm24`, or `float32` |
| `ensemble_takes` | integer | batched AR takes | runner 1–16 | 1 | single WAV adapter | Engine-fixed at 1 | omitted; values other than 1 are rejected |
| `ensemble_prefix_frames` | integer | shared intro frames (~25/s) | ≥ 0 | 0 | `ensemble_takes` > 1 | Engine-fixed | omitted unless set; unused while takes stay 1 |

Setting both CFG scales to `1` removes CFG’s *effect* but the runtime still computes uncond branches. Zero is rejected.

## Session and start settings that affect generation

The Studio memory switch gets applied when the runner starts each job. Other session settings below either depend on the selected model package or use backend-specific execution paths.

| Field | Type | Units | Limits | Default | Dependencies | UI | Actual request value |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `minimax_music3.language_model_gguf` | string | filename | pinned mix | `language_model_q4_0.gguf` | catalog files | Engine-fixed | `--session-option minimax_music3.language_model_gguf=language_model_q4_0.gguf` |
| `minimax_music3.rvq_depth_decoder_gguf` | string | filename | pinned mix | `rvq_depth_decoder_q8_0.gguf` | catalog files | Engine-fixed | `--session-option minimax_music3.rvq_depth_decoder_gguf=rvq_depth_decoder_q8_0.gguf` |
| `minimax_music3.flow_transformer_gguf` | string | filename | pinned mix | `transformer_q4_0.gguf` | catalog files | Engine-fixed | `--session-option minimax_music3.flow_transformer_gguf=transformer_q4_0.gguf` |
| `minimax_music3.weight_type` | enum | storage dtype | `native`, `bf16`, `f16`, `q8_0`, `q4_0`, `q4_k` | `native` | must not combine with GGUF selection | none | omitted |
| `minimax_music3.mem_saver` | bool | VRAM staging | true/false | `true` | `pipeline_overlap` requires false | Advanced | `--session-option minimax_music3.mem_saver=<bool>` for stored values |
| `minimax_music3.pipeline_overlap` | bool | second stream | true/false | `false` | `mem_saver=false`; long jobs / nondefault hops stay sequential | Session | omitted |
| `minimax_music3.perf_mode` | enum | attention buckets | `off`, `cuda_perf` | `off` | CUDA; changes sampled output | Session | omitted |
| `minimax_music3.kv_cache_alignment` | integer | attention bucket | ≥ 1; 256 with `cuda_perf` | 1 | `perf_mode` | Session | omitted |
| `minimax_music3.graph_arena_mb` | integer | host MiB | ≥ 1 | 32 | none | Session | omitted |
| `minimax_music3.weight_context_mb` | integer | host MiB | ≥ 1 | 32 | none | Session | omitted |
| backend | enum | device | cuda/metal/vulkan/cpu | job backend | native release hold | Settings / catalog platforms | `--backend <name>` |
| threads | integer | backend and OpenMP workers | CLI setting | 4 | backend | none | omitted |
| timeout | float | minutes | Settings | 30 | job wall clock | Settings | WavJob timeout, not a CLI flag |
| `MM3_LEGACY_ROPE` / `MM3_LEGACY_GLU` / `MM3_DEPTH_GPU_*` | env | kernels | unset / `1` | unset | process environment | none | not forwarded |

`condition_encoder.gguf` and `vocoder.gguf` have no session-option override; the loader uses those filenames in the package root.

## Modes and precision

Only **offline** generation is supported. There is no streaming/realtime MiniMax path in this pin.

The desktop catalog pins one GGUF mix. The runner also accepts alternate component GGUFs such as language Q8_0, depth Q4_K, and flow Q8_0. Additional Studio precision choices would each need a verified package and hardware profile. [audio.cpp component selection](https://github.com/0xShug0/audio.cpp/blob/main/docs/models/minimax_music3.md#component-selection)

The pinned Metal runner wrote PCM24 with memory saving off. The queue-to-export smoke test also preserved Float32 stereo at 44.1 kHz. With `ensemble_takes=2`, `ensemble_prefix_frames=50`, and `--out-dir` the runner wrote two distinct stereo Float32 WAV files named `take_01.wav` and `take_02.wav`. All were about 9.98 seconds from a 10-second budget. Native ensemble generation in Studio requires collecting named outputs and saving each take as a separate song. The Studio versions control currently runs independent jobs.

## Legacy jobs

Jobs stored before the sampling controls have no `params.minimax` object. They inherit the CLI sampling defaults and memory saver on, and write WAV16. Existing jobs with a partial options object inherit the same defaults for omitted values.

## Runner-boundary regression

`engine::minimax_music3::tests::forwards_a_non_default_flow_step_count_to_the_runner` sends `minimax.num_inference_steps = 48` (CLI default 30) and requires `--request-option num_inference_steps=48` while leaving unset CFG/top-k flags off the argv.

The Studio submits WAV format and memory settings in `params.minimax`. The adapter stores the effective values and maps them to `--out-format` and `--session-option`.

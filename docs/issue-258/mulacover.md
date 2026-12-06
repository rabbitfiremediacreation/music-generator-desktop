# MuLaCover — generation parameter inventory (#289)

Pinned runtime: **audio.cpp v0.9.5**, revision [`61c7838baf1f7f34769b5b7bd369c0d78edf9535`](https://github.com/0xShug0/audio.cpp/releases/tag/v0.9.5). Launcher: `engine/providers/audio.cpp/audiocpp_cli`. The complete GGUF embeds the model contract (`--model-spec-override embedded`). Backend on the released desktop profile: Metal, macOS aarch64, 64 GiB unified memory.

Request options are identical for both pinned precisions. Desktop jobs use **reference audio**. The runner also accepts **melody/chord MIDI** (optional drum MIDI). Those modes are mutually exclusive.

Official runner page: [audio.cpp MuLaCover](https://github.com/0xShug0/audio.cpp/blob/61c7838baf1f7f34769b5b7bd369c0d78edf9535/docs/models/mulacover.md) · GGUF pin [`57de533382ad47d5527e7562d1f80c41f769553b`](https://huggingface.co/audio-cpp/audio.cpp-gguf/blob/57de533382ad47d5527e7562d1f80c41f769553b/MuLaCover-GGUF/README.md).

## Profiles and precision

| Catalog `synthesis` | Precision | Package | Expert | Estimated RAM | Model path |
| --- | --- | --- | ---: | ---: | --- |
| `mulacover-noncommercial` | Q8_0 | `mulacover/MuLaCover-Q8_0.gguf` | yes | 14 GiB | the GGUF file; embedded spec |
| `mulacover-noncommercial-f16` | F16 | `mulacover/MuLaCover-F16.gguf` | yes | 19 GiB | the GGUF file; embedded spec |

Shared catalog capabilities: `min_duration` 10 s, `max_duration` 180 s, `max_variants` 1 for a fixed seed, `prompt` false, `lyrics` true and required in vocal mode, `instrumental_experimental` true, `bpm` false, `advanced` false, `analysis` false, `reference_audio` true, `max_seed` 4 294 967 295 (`u32::MAX`). MuLaCover reference tempo is `mulacover.bpm`.

Upstream pins: MuLaCover weights `0f5ca612a41134738a14a28f95ed80bfa9b52adc`, package author base `bbbaef2b31835c2ef5172ff528dbe325230d46fb`, reference implementation `e27fa7fa0da7c9817879cc6210cc5693f9327946`. HeartCodec `58ec14fd02a123316e4fdaa9fe49fa7a902d1a6f`. Qwen3-Embedding-0.6B `97b0c614be4d77ee51c0cef4e5f07c00f9eb65b3`.

## Modes

| Mode | Desktop today | Runner |
| --- | --- | --- |
| Reference audio | Creator WAV picker, 16-bit PCM, mono/stereo, 8–48 kHz, ≤60 MiB, lead singing required | `--audio` after SoXR resampling. Tempo estimated unless `bpm` is set. |
| Melody/chord MIDI | not in Studio | `--request-option melody_file=` and `chord_file=` required. Optional `drum_file=`. Musical ticks; MIDI tempo metadata is not a generation BPM. |
| Mixed audio + MIDI | rejected | mutually exclusive |

## Job request parameters

Values in **Runner** are `--request-option key=value` tokens, except seed (`--seed`) and the audio path (`--audio`). Sampling JSON lives under `params.mulacover`. Absent `mulacover` (legacy rows) restores the defaults below. Shared `inference_steps` / `cfg_scale` overlay codec steps and generator CFG when #287 stores them; nested fields win.

| Field | Type | Unit | Bounds | Default | Dependencies | UI today | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `reference_audio` | SHA-256 id | — | required in audio mode | none | audio mode | WAV picker + rights switch | `--audio` (resolved local copy) |
| `lyrics` | string | UTF-8 text | required in vocal mode, no NUL (admission 8 KiB with style) | user-supplied in vocal mode | experimental mode substitutes `[Intro]`, `[Interlude]`, and `[Outro]` | Lyrics mode and text | `lyrics=` |
| `style` → `tags` | string | named style fields | required, trimmed non-empty | none | not ACE comma tags | Style (`mulacover_style_hint`) | `tags=` |
| `duration` → `duration_sec` | float | seconds | catalog 10…180; runner `> 0`; spec default 300 | app stores the form value | budget; model may stop at EOS | Maximum length | `duration_sec=` |
| `seed` | int | — | 0…`u32::MAX`, or −1 then resolved at enqueue | spec 1234; app −1 → random `u32` | — | Seed | `--seed` |
| `mulacover.temperature` | float | sampling temperature | `> 0`, finite | **1.0** | audio-token sampler | dedicated Advanced | `temperature=` |
| `mulacover.top_k` | int | candidate tokens | `≥ 1` | **250** | audio-token sampler | dedicated Advanced | `top_k=` |
| `mulacover.guidance_scale` | float | generator CFG | `> 0`, finite; `> 1` enables both branches | **1.5** | generator | dedicated Advanced; optional shared `cfg_scale` | `guidance_scale=` |
| `mulacover.num_inference_steps` | int | codec flow steps | 1…200 | **10** | HeartCodec flow solver | dedicated Advanced; optional shared `inference_steps` | `num_inference_steps=` |
| `mulacover.codec_guidance_scale` | float | codec CFG | `> 0`, finite | **1.25** | HeartCodec | dedicated Advanced | `codec_guidance_scale=` |
| `mulacover.bpm` | float | BPM | `> 0`; audio only | omitted → estimated from the WAV | audio mode | dedicated Advanced | `bpm=` |
| `mulacover.melody_file` | path | MIDI | required with `chord_file` in MIDI mode | unset | MIDI mode | not in Studio | `melody_file=` |
| `mulacover.chord_file` | path | MIDI | required with `melody_file` in MIDI mode | unset | MIDI mode | not in Studio | `chord_file=` |
| `mulacover.drum_file` | path | MIDI | optional | unset | MIDI mode | not in Studio | `drum_file=` |

Do not treat ACE `inference_steps` / `lm_temperature` as MuLaCover fields unless the catalog `inference` range is added. Codec steps default to 10, not ACE 50. `lm_temperature` is not the MuLaCover audio-token temperature. Catalog `bpm` stays off; reference tempo is nested.

Output is 48 kHz stereo PCM16 WAV. Duration is a generation budget (`duration_is_limit`). Context is 8,192 tokens; symbolic conditioning is limited to 5,000 sixteenth notes. Offline generation uses 12.5 audio-code frames per second.

## Session / start settings

These affect generation but are not per-song editor fields today.

| Field | Type | Unit | Bounds | Spec / launcher default | App effective | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `--threads` | int | CPU threads | `≥ 1` | launcher **4** (`audiocpp_backend_config.threads`) | 4, not forwarded | none | `--threads` after the launcher patch |
| `--backend` | enum | — | `metal` on the released profile | platform pin | Metal | none | `--backend` |
| `--model-spec-override` | string | — | `embedded` | embedded GGUF contract | always `embedded` | none | `--model-spec-override` |
| `--log` / `--task gen` / `--family mulacover` | — | — | — | required | always sent | none | CLI flags |

The current launcher does not parse `--threads`; it hardcodes 4. Patch: [`.cache/issue-258/289/audio-cpp-launcher.patch`](../../.cache/issue-258/289/audio-cpp-launcher.patch). MIDI already works through `--request-option`; no extra C++ path is required for that mode.

## Legacy jobs

Rows enqueued before this change have no `params.mulacover` and store `inference_steps: 0`. The runner previously omitted sampling flags and used temperature 1, top_k 250, guidance 1.5, codec steps 10, codec guidance 1.25, and automatic BPM. A retry of those rows must not invent ACE advanced controls.

New jobs should persist `params.mulacover` via `engine::mulacover::persist_effective_params` at enqueue (#287 owns `db.rs`). Until that lands, `result_meta.mulacover` still records the effective values used for the run.

## Non-default tracer

`params.mulacover.temperature = 0.7` and `num_inference_steps = 20` become `--request-option temperature=0.7` and `--request-option num_inference_steps=20` for both Q8_0 and F16. Tests: `engine::mulacover::options::tests::a_non_default_temperature_reaches_the_runner_for_both_precisions` and `engine::mulacover::tests::both_precisions_share_the_pinned_runtime_and_pass_overrides`.

## Shared files not edited here

Catalog, `GenerateRequest`, editor, admission/DB, and the shared audio.cpp launcher stay with #287. Suggested wiring: [`.cache/issue-258/289/README.md`](../../.cache/issue-258/289/README.md) (gitignored cache). Do not apply patches onto `frontend/browser-preview.ts`.

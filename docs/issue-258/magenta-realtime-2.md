# Magenta RealTime 2 Small · Issue #284 for #258

Inventory of every generation value the pinned Magenta RealTime 2 C++/MLX recorder actually uses. Shared editor, `GenerateRequest`, catalog and database wiring is owned by the common #258 layer ([#287 in the parent split](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/287)); proposed patches live in [`.cache/issue-258/284`](../../.cache/issue-258/284/WIRING.md).

## Pinned revisions

| Component | Revision | Role |
| --- | --- | --- |
| Runtime source (`scripts/desktop/prepare-magenta.mjs`, catalog `runtime.revision`) | `694a545e4ba0b88bf1150137b129582166d3e07f` | `magentart::core` `MLXEngine` + Studio recorder |
| Weights | `010aa0dcb0dfd27b24f0ad07b4dad63e8f9521cc` | `google/magenta-realtime-2` Small MLX graph, initial state, MusicCoCa, SpectroStream encoder |
| Catalog profile | `mrt2_small` only | 230M Small. `mrt2_base` (2.4B) is not admitted |
| Precision | exported `.mlxfn` + `mrt2_small_state.safetensors` | No Q8/FP16/GGUF variants. Inference is MLX on Metal |
| Output | 48 kHz stereo PCM16 WAV | Fixed recorder header |
| Platforms | macOS aarch64, 64 GiB unified memory | Catalog `platforms`; other OS/arch stay empty |

The native recipe hash in `MAGENTA_RUNTIME.json` includes [`record.cpp`](../../scripts/desktop/magenta-runtime/record.cpp). Changing optional flags requires rebuilding the Magenta engine package.

## Supported precision and mode

One instrumental text-conditioned capture per job. The Small MLX graph is the only cataloged precision. MusicCoCa encodes the combined style/prompt caption. Live multi-prompt blends, audio prompts, MIDI notes, onset mode and style switches during capture stay disabled in Studio.

## Job fields

| Field | Type | Units | Bounds | Default | Dependencies | UI | Forwarded value |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `caption` | string | UTF-8 style/prompt | non-empty after trim; no NUL; with other native text ≤ 8 KiB | required | `prompt: true`; lyrics off | Direct: Prompt (style tags optional; queue concatenates style + prompt) | positional `PROMPT` → `MLXEngine::set_text_prompt` |
| `duration` | number | seconds of capture | 10–120 inclusive | form 90; catalog min 10 | catalog `min_duration` / `max_duration`; 25 Hz frames | Direct: Recording duration | positional `SAMPLE_FRAMES` = `round(duration * 48000)` |
| `seed` | integer | `set_seed_rotation` | 0–1_000_000_000, or `-1` at enqueue | `-1` → resolved before the runner | catalog `max_seed`; `max_variants` 1 | Direct: Seed | positional `SEED` → `MLXEngine::set_seed_rotation` |
| `magenta.temperature` | float | token sampling temperature | 0–5 inclusive, finite | **1.0** when omitted (`MLXEngine` atomic default) | absent object on old jobs | Magenta sampling (advanced) | `--temperature T` → `set_temperature` |
| `magenta.top_k` | integer | RVQ top-k | 1–1024 (`kVocabSize`) | **100** when omitted | absent object on old jobs | Magenta sampling | `--top-k K` → `set_top_k` |
| `magenta.cfg_musiccoca` | float | MusicCoCa CFG scale | 0–20 inclusive, finite | **3.0** when omitted | text prompt; 0 still writes a masked uncond branch | Magenta sampling | `--cfg-musiccoca V` → `set_cfg_musiccoca` |
| `magenta.drumless` | bool | drum token mask | true/false | **false** when omitted | no MIDI required | Magenta sampling checkbox | `--drumless` only when true → `set_drumless(true)` |

Old jobs without `params.magenta` keep the six positional recorder arguments. The C++ engine then uses temperature 1.0, top-k 100, MusicCoCa CFG 3.0 and drums enabled. Unknown keys under `magenta` are rejected (`deny_unknown_fields`).

`GenerateRequest.inference_steps` stays unused (`capabilities.advanced` is false). Do not store Magenta CFG in the shared `cfg_scale` field; that maps to other engines.

## Pinned, not a job override

| Value | Current pin | Why it stays pinned |
| --- | --- | --- |
| Model | `models/mrt2_small/mrt2_small.mlxfn` + matching initial state | Recorder loads Small by path |
| MusicCoCa / SpectroStream | nine catalog files | Bundle layout, not selectable |
| `cfg_notes` | 5.0 | MIDI disabled in Studio |
| `cfg_drums` | 1.0 | MIDI disabled in Studio |
| `unmask_width` | 0 | MIDI onset unmask; live controls off |
| `onset_mode` | 0 (mask onsets) | MIDI disabled |
| Multi-prompt blend / PCA | unused | `set_text_prompt` is a single caption |
| Audio prompt / prefill clip | unused | Instrumental text capture only |
| Live style switch mid-take | unused | Fresh process per job; documented probe only |
| Capture buffer | 2× 40 ms blocks | Real-time underrun trade-off; four-block trial is not Studio |
| Frame | 1920 samples, 25 Hz, 48 kHz stereo PCM16 | SpectroStream / `kFrameSamples` |
| Variants | 1 per runner | Studio queues up to 10 jobs with a random seed |
| Lyrics / BPM / analysis | off | Catalog capabilities |
| Session timeout | 120 s load + recording length | Adapter, not a song field |
| Expert Mode | required to pick the profile in normal builds | Admission, not inference |

## Real-time recording constraints

The recorder writes a timed WAV on a 40 ms clock. Missing blocks are filled with silence so the file length matches the requested duration. First-audio, underrun count, peak RSS and a realtime boolean are stored in `result_meta.stream_metrics`. Hardware acceptance on M5 Pro did not keep pace with the capture clock. Do not expose buffer depth, GPU keepalive or MIDI as editor fields until live capture is a product mode.

## Tests that prove a non-default reaches the runner

- Rust: [`src-tauri/src/engine/magenta/tests.rs`](../../src-tauri/src/engine/magenta/tests.rs) `capture_forwards_a_non_default_style_cfg_to_the_recorder` maps `magenta.cfg_musiccoca = 1.5` (engine default 3.0) plus temperature 0.7, top-k 40 and `drumless` onto `--cfg-musiccoca 1.5 --temperature 0.7 --top-k 40 --drumless` after the legacy positional arguments. `capture_keeps_legacy_recorder_arguments_when_magenta_options_are_omitted` keeps the six-argument list when `magenta` is absent or `{}`.
- Frontend: [`frontend/magenta/MagentaFields.test.ts`](../../frontend/magenta/MagentaFields.test.ts) accepts those overrides and rejects out-of-range values.

Full MLX inference is not required on this host. Offline queue QA remains `jobs::magenta_qa::magenta_offline_queue`.

## UI and persistence (owned by #287)

The editor already collects prompt, recording duration (10–120 s) and seed. Sampling fields live in Magenta-owned [`frontend/magenta/MagentaFields.tsx`](../../frontend/magenta/MagentaFields.tsx). #287 should add `magenta` on `GenerateRequest` / `Generation`, restore omitted objects as engine defaults on retry, and keep old jobs without `magenta` on the six-argument recorder path. Suggested catalog flag, admission snapshot compatibility and form wiring are in `.cache/issue-258/284`.

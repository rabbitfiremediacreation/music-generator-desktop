# Stable Audio 3 Medium — generation parameters (#282)

Inventory for [GitHub #282](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/282) under [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Unique constraints live in [`src-tauri/src/engine/stable_audio_medium.rs`](../../src-tauri/src/engine/stable_audio_medium.rs) and [`frontend/stable-audio-medium.ts`](../../frontend/stable-audio-medium.ts). Family launcher, shared editor, catalog and DB wiring: [`.cache/issue-258/282/WIRING.md`](../../.cache/issue-258/282/WIRING.md).

## Pinned runtimes

Desktop generation uses **audio.cpp 0.9.5** ([`61c7838baf1f7f34769b5b7bd369c0d78edf9535`](https://github.com/0xShug0/audio.cpp/tree/61c7838baf1f7f34769b5b7bd369c0d78edf9535)) and `model_specs/stable_audio.json` for every Medium precision. macOS arm64 Metal is the catalog platform. CUDA is published upstream and unused here.

| Precision | Catalog `synthesis` | Weights | Revision |
| --- | --- | --- | --- |
| Safetensors (native) | `stable-audio-3-medium` | `stabilityai/stable-audio-3-medium` | `d4d3579395a8ac0df4ab13b5b1d7138ce7290f81` |
| Q8_0 GGUF | `stable-audio-3-medium-q8_0` | `audio-cpp/audio.cpp-gguf` `Stable-Audio-3-Medium-GGUF/` | `33120a4cfdf0d56786db934a03a093d4675de938` |
| F16 GGUF | `stable-audio-3-medium-f16` | same GGUF repo | `33120a4cfdf0d56786db934a03a093d4675de938` |

Request bounds and defaults are the same across the three precisions. The ModelPicker also lists `stabilityai/stable-audio-3-optimized` (`30cb2644da54bfa63275d1bc7f1fa67fc718680f`) as a **reference only**. MLX, LiteRT and TensorRT are not desktop generation runtimes.

## Modes

| Mode | Desktop today | Runner |
| --- | --- | --- |
| Text-to-music (instrumental) | Yes. Prompt is prefixed `TrackType: Music, VocalType: Instrumental, …` | `--task gen --family stable_audio --text …` |
| SFX | No. That is Small SFX (#292). | Same family spec, different prompt and 10 s cap. |
| Audio-to-audio (`init_audio`) | Spec-supported. Catalog `reference_audio` is false, so the shared editor does not offer a WAV. | `--audio` + `audio_input_kind=init_audio` + `init_noise_level` |
| Inpaint (`inpaint_audio`) | Same: spec-supported, not a current desktop job. | `--audio` + mask start/end seconds |

## Parameters

Field names below are the stored job / editor names. `Runner` is the audiocpp_cli token actually sent.

| Field | Type | Units | Bounds | Default | Dependencies | UI | Request |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `duration` | float | seconds | 5–380 inclusive. Fractional values allowed. **Not** the shared 900 s “ignore recommended duration” override. | Spec `duration_sec` default **120**. Studio preference 90 is valid. | Independent of precision. | Direct duration slider (catalog min/max). Restore-defaults uses 120. | `--request-option duration_sec={seconds}` |
| `seed` | integer | RNG | 0–2147483647, or −1 before enqueue (resolved to a concrete seed). | −1 in the editor; the job always stores a resolved seed. | Studio queues up to 10 jobs with a random seed. | Direct seed field (`advanced: false` profiles). | `--seed {u32}` |
| `inference_steps` | integer | diffusion steps | 1–200 (app cap). Runner spec only requires ≥ 1. | **8** (`num_inference_steps` in the pinned spec). Missing or 0 on old jobs → 8. | Same for all precisions and modes. | Advanced “Steps”. Shared ACE iterations slider is gated on `advanced`. | `--request-option num_inference_steps={n}` |
| `guidance_scale` | float | CFG | 0–20 | **1** | Couples with APG. | Advanced “Guidance”. | `--request-option guidance_scale={n}` |
| `apg_scale` | float | APG | 0–20 | **1** | Couples with CFG. | Advanced “APG”. | `--request-option apg_scale={n}` |
| `sampler_mode` | enum | — | `pingpong`, `euler` | **pingpong** when omitted (legacy jobs inherit this unique-module default so a repeat is explicit). Spec lists no default. | Independent. | Advanced select. | `--request-option sampler_mode={mode}` |
| `negative_prompt` | string | text | Optional, no NUL | omitted | Pipe-separated batches exist in the spec; Studio variants run as separate jobs. | Advanced, not shown until #287 wants it. | `--request-option negative_prompt={text}` |
| `audio_input` | path | WAV | Required when `audio_input_kind` is set | omitted → text-to-music | Needs `audio_input_kind`. Catalog currently has `reference_audio: false`. | Unsupported until catalog + shared picker. Unique fields stub the kind. | `--audio {path}` |
| `audio_input_kind` | enum | — | `init_audio`, `inpaint_audio` | `init_audio` when a WAV is present | Requires `audio_input` | Unique select (Off / init / inpaint). | `--request-option audio_input_kind={kind}` |
| `init_noise_level` | float | strength | 0–1 | **1** | Only with audio input. | Unique slider when a kind is selected. | `--request-option init_noise_level={n}` |
| `inpaint_mask_start_sec` / `inpaint_mask_end_sec` | string | seconds CSV | Required for inpaint | omitted | `audio_input_kind=inpaint_audio` | Unique text fields. | matching `--request-option` names |
| `caption` / `prompt` | string | text | Non-empty, no NUL. `\|` rewritten to `,` | none | Music prefix applied by the launcher. | Direct prompt + style (joined as caption). | `--text TrackType: Music, VocalType: Instrumental, {caption}` |

## Session / start settings that affect generation

| Setting | Type | Default in spec | Desktop today | UI |
| --- | --- | --- | --- | --- |
| `stable_audio.mem_saver` | bool | false | **Hardcoded true** | Not editable. Releases staged graphs after each request. |
| `max_batch` | int ≥ 1 | 1 | Not forwarded; Studio variants run as separate jobs | Hidden |
| `weight_type` | enum | native | Not forwarded | Hidden |
| `duration_padding_sec` | float ≥ 0 | 6 | Not forwarded; runner default applies | Hidden |
| `truncate_output_to_duration` | bool | true | Not forwarded; runner default applies | Hidden |
| `chunked_decode` | bool | true | Not forwarded; runner default applies | Hidden |
| `batch_size` | int ≥ 1 | 1 | Not forwarded | Hidden |

## Family launcher vs this unique module

#281 now forwards `duration_sec`, `num_inference_steps`, `guidance_scale` and optional APG/sampler/audio from [`stable_audio.rs`](../../src-tauri/src/engine/stable_audio.rs). This unique module still owns Medium-only bounds (5–380 s, never 900 s), always-explicit APG/sampler, nested `stable_audio` options, and the runner-boundary test. Apply `.cache/issue-258/282` so Medium jobs use `cli_arguments`.

Old jobs stored `{caption, duration, seed}` without steps. Repeating them must keep **8 / CFG 1 / APG 1**, not ACE-Step’s 50-step `effective_steps` default. Catalog `inference` for the three Medium profiles is staged as `.cache/issue-258/282/catalog.inference.json`.

## Regression

`src-tauri/tests/stable_audio_medium.rs` sends duration 45 s, seed 7, **16 steps**, CFG **2**, APG **1.5**, sampler `euler` and asserts the exact argv, including `num_inference_steps=16`.

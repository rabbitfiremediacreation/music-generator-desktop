# MAGNeT Small 30s generation parameters

Issue [#286](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/286) for [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Profile: `magnet-small-30secs`.

## Pinned runner

| Field | Value |
| --- | --- |
| Runtime | AudioCraft 1.3.0 local CPU bundle |
| AudioCraft source | https://github.com/facebookresearch/audiocraft/tree/72cb16f9fb239e9cf03f7bd997198c7d7a67a01c |
| Desktop revision | `72cb16f9fb239e9cf03f7bd997198c7d7a67a01c+desktop.1` |
| Checkpoint | [facebook/magnet-small-30secs](https://huggingface.co/facebook/magnet-small-30secs/tree/7d62a3ef839d51abb5f087ac72732d6f45301460) `@7d62a3ef839d51abb5f087ac72732d6f45301460` |
| Sampling API | `MAGNeT.set_generation_params` in `audiocraft/models/magnet.py` |
| Seed API | `torch.manual_seed` in `scripts/desktop/audiocraft-runtime/audiocraft_synth.py` before `model.generate` |
| Precision | PyTorch FP32 on CPU. The catalog ships one PyTorch archive pair. No AMP, GGUF or quantized MAGNeT variant. |
| Device | Apple Silicon CPU only (`platforms.backend = cpu`, 64 GiB RAM gate) |

MAGNeT is a non-autoregressive masked transformer over 32 kHz EnCodec with **four RVQ codebooks at 50 Hz**. `MAGNeT.__init__` sets `self.duration = self.lm.cfg.dataset.segment_duration` (30 s for this checkpoint) and then calls `set_generation_params()` with the signature defaults. The current desktop runner does not call `set_generation_params` for MAGNeT, so those signature defaults are the values that actually run today.

MusicGen's `duration=` argument is not part of MAGNeT's sampling API. Duration is a checkpoint property.

## Modes

| Mode | Notes |
| --- | --- |
| Text-to-music | Only supported MAGNeT path. Caption/style description, one variant, fixed 30 s WAV. |
| Continuation / melody | Not in the desktop runner. `self_wav` match-on-eval is left as upstream loaders set it. |
| audio-magnet (SFX) | Different checkpoint and paper defaults (temperature 3.5, top-p 0.8, max CFG 20). Not this profile. |
| 10-second MAGNeT | Different checkpoint (`magnet-small-10secs`). Stage-1 recommendation is 20, not 60. |

## Parameter inventory

`UI` is the intended editor placement. Shared editor/request/catalog/DB wiring is staged for #287 under `.cache/issue-258/286`. Shared AudioCraft CLI/adapter wiring is staged for #285 in the same folder. `Runner` is the value that reaches `MAGNeT.set_generation_params` or the existing `--seed` / `--duration` flags.

| Field | Type | Units | Bounds | Studio / catalog default | Omitted / legacy job | UI | Runner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `duration` | float | seconds | exactly 30 | 30 (catalog `min_duration` = `max_duration`) | 30 | Direct (fixed hint) | `--duration` 30; not passed to `set_generation_params` |
| `seed` | integer | unsigned 32-bit | −1 random, else 0–2³²−1 | −1 | resolved song seed | Direct (catalog `advanced` is false) | `--seed` then `torch.manual_seed`; MAGNeT has no seed kwarg |
| `use_sampling` | bool | — | — | `true` | `true` | Advanced | `set_generation_params(use_sampling=)` |
| `temperature` | float | softmax temperature | 0–20 | 3.0 | 3.0 | Advanced | `set_generation_params(temperature=)`; stored internally as `temp` |
| `top_p` | float | nucleus | 0–1 | 0.9 | 0.9 | Advanced | `top_p`. 0 disables nucleus and uses `top_k` |
| `top_k` | integer | tokens | ≥ 0 | 0 (disabled while `top_p` > 0) | 0 | Advanced | `top_k` |
| `max_cfg_coef` | float | CFG start | 0–50 | 10.0 | 10.0 | Advanced | `max_cfg_coef` (anneals toward min) |
| `min_cfg_coef` | float | CFG end | 0–50, ≤ max | 1.0 | 1.0 | Advanced | `min_cfg_coef` |
| `decoding_steps` | 4 integers | masking iterations per codebook | each 1–200 | `[20, 10, 10, 10]` | `[20, 10, 10, 10]` | Advanced → Decoding stages | `decoding_steps` |
| `span_arrangement` | enum | — | `nonoverlap`, `stride1` | `nonoverlap` | `nonoverlap` | Advanced → Decoding stages | `span_arrangement` |
| `prompt` / `caption` | string | — | non-empty, no NUL | required | required | Direct | `--prompt=` |
| `variants` | integer | jobs | 1–10 with a random seed | 1 | 1 with a fixed seed | Versions with a random seed | one `generate` call per variant |
| ACE `inference_steps` / `lm_temperature` | — | — | unused | unused | unused | Hidden | not forwarded |

Dependencies: `top_p > 0` ignores `top_k`. `use_sampling = false` is argmax decoding; temperature / top-p / top-k are still forwarded but unused by MAGNeT. `min_cfg_coef` must not exceed `max_cfg_coef`. Duration cannot be extended. Precision cannot be selected.

The Gradio demo and MAGNeT notebook recommend **stage 1 = 20 × (segment_duration // 10)** and `span_arrangement = stride1` for music. For this 30 s checkpoint that is `[60, 10, 10, 10]` + `stride1`. Those are **not** the values `set_generation_params()` applies today. They are exposed as editable Advanced fields. Old jobs without `params.magnet` keep `[20, 10, 10, 10]` and `nonoverlap`.

## Actual runner values

Unique MAGNeT resolution lives in `scripts/desktop/audiocraft-runtime/magnet_generation.py` and `src-tauri/src/magnet.rs`. After #285 applies the staged CLI patch, `audiocraft_synth.generate` calls `magnet_generation.apply(model, …)` for this profile only.

| Control | What the runner receives today | After MAGNeT wiring |
| --- | --- | --- |
| Duration | `--duration 30`, WAV length `int(30 * 50) * 640` samples | unchanged |
| Seed | `torch.manual_seed(seed)` | unchanged |
| Sampling | MAGNeT constructor defaults (`temperature` 3.0, `decoding_steps` `[20, 10, 10, 10]`, `span_arrangement` `nonoverlap`). The shared runner currently rejects MusicGen sampling flags on MAGNeT. | explicit `set_generation_params`; shared `--temperature`/`--top-k`/`--top-p`/`--use-sampling` plus MAGNeT `--decoding-steps`/`--span-arrangement`/`--max-cfg-coef`/`--min-cfg-coef` |
| Non-default regression | not forwarded | `temperature=1.5`, `decoding_steps=[60, 10, 10, 10]`, `span_arrangement='stride1'` |

Legacy songs without `params.magnet` keep previous behaviour: constructor defaults, 30 s clip, unsigned 32-bit seed.

## Tests

- `scripts/desktop/audiocraft-runtime/test_magnet_generation.py`: API defaults, legacy omit, invalid combinations, and a mock `set_generation_params` call with temperature 1.5 and 30 s stages.
- `src-tauri/tests/magnet.rs`: the same contract plus `--temperature 1.5` / `--decoding-steps 60,10,10,10` on the AudioCraft CLI.
- `frontend/magnet-small.test.tsx`: catalog pins, omitted defaults, editor mapping, model-change drop, restore-defaults control.

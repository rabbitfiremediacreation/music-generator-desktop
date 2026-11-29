# Text2midi generation parameters

Inventory for [GitHub #288](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/288) inside [#258](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/258). Values are taken from the pinned AMAAI Lab decoder and the desktop CPU runner.

## Pinned runtime

| Item | Value |
| --- | --- |
| Runtime | Text2midi (PyTorch) `text2midi.py` / packaged `text2midi-runner` |
| Source | https://github.com/AMAAI-Lab/Text2midi |
| Decoder / runner revision | `f3245ee402b29ba00b86c6eb9813032f3f05954f` |
| Weights | `amaai-lab/text2midi` @ `9bc91479c4a9b08a9a28a7dcfb3f1a56ee2ded36` (`pytorch_model.bin`) |
| Encoder | `google/flan-t5-base` @ `7bcac572ce56db69c1ea7c8af255c5d7c9672fc2` |
| Precision | CPU FP32 only. No GGUF or GPU catalog variant. |
| Output | Standard MIDI `.mid` (`output_kind: midi`) |
| Catalog duration | `min_duration` 0 / `max_duration` 0 (no audio length control) |
| Decoder architecture | width 768, 8 heads, 18 layers, FFN 1024, positional table 2048 |

The REMI vocabulary in `src-tauri/resources/text2midi/vocab_remi.json` is pinned. Changing beat resolution, programs, tempo bins, or special tokens would disagree with the checkpoint.

## Job request values

Adapter JSON lives under `params.text2midi`. Missing keys keep the CLI defaults so old jobs stay bit-compatible with the previous argument list (`--model-dir`, `--prompt`, `--output`, `--seed` only). The runner boundary is `--max-tokens` and `--temperature`.

| Field | Type | Units | Bounds | Default | Dependencies | UI | Actual runtime value |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `caption` / prompt | string | caption | non-empty, no NUL, ≤ 8 KiB | required | none | Direct: Prompt | `--prompt=<caption>` |
| `seed` | integer | u32 | 0–4294967295 or −1 (random at enqueue) | −1 → resolved u32 | `max_seed` 4294967295; up to 10 jobs with a random seed | Direct: Seed | `--seed=<u32>` |
| `max_tokens` | integer | REMI tokens | 1–2000 | 512 | decoder loop; export note count | Direct | `--max-tokens=<n>` when set |
| `temperature` | float | sampling temperature | 0–2, finite | 1.0 (unscaled multinomial) | 0 is greedy last-position argmax | Advanced | `--temperature=<n>` when set |

Setting `temperature` to `1` matches the previous unscaled `log_softmax` + `multinomial` draw, including sampling every sequence position and keeping the last token. Zero disables sampling.

## Token count and MIDI export

The runner always emits exactly `max_tokens` REMI ids (no EOS stop). `miditok` REMI then decodes those ids to a `symusic` score and writes `.mid`.

- 512 tokens is the historical budget used by every job before this change.
- Raising the budget lengthens wall-clock time (one decoder step per token) and usually increases note, bar, and tempo events in the exported file.
- The file is the song: library export copies the `.mid` bytes. There is no duration slider, WAV render, or BPM override.
- `inspect()` records `midi.notes`, `midi.note_tracks`, and `midi.tempo_events`. Zero notes is still an error.
- Token count is not note count. REMI also spends tokens on `Bar`, `Position`, `Tempo`, `TimeSig`, `Program`, `Velocity`, and `Duration`.
- The positional table is 2048 long. 2000 generated tokens plus the BOS starter stay inside that table. The upstream `PositionalEncoding` indexes the batch axis, which this pin preserves.

## Pinned decoder and encoder values (not job controls)

| Field | Type | Units | Bounds | Default | Dependencies | UI | Actual runtime value |
| --- | --- | --- | --- | --- | --- | --- | --- |
| FLAN-T5 `max_length` | integer | encoder tokens | 512 | 512 | `flan-t5-base` | Engine-fixed | `tokenizer(..., truncation=True, max_length=512)` |
| PyTorch threads | integer | CPU threads | `min(4, cpu_count)` | same | CPU runtime | Engine-fixed | `torch.set_num_threads(...)` |
| Device | enum | backend | `cpu` | `cpu` | catalog platform | Engine-fixed | `map_location="cpu"` |
| Sampling | enum | next-token | multinomial, last position | temperature 1.0 | `max_tokens` | see `temperature` | `decoder.sample_next_token` |
| REMI `beat_res` | map | steps/beat | `0–1:12`, `1–2:4`, `2–4:2`, `4–8:1` | pinned vocab | tokenizer | Engine-fixed | `vocab_remi.json` |
| REMI tempos | integer bins | BPM | 32 bins over 40–250 | pinned vocab | `use_tempos` | Engine-fixed | decoded `set_tempo` events |
| REMI velocities | integer bins | MIDI velocity | 32 bins | pinned vocab | notes | Engine-fixed | decoded note-on velocity |
| Programs | MIDI programs | 0–127 plus drums `-1` | pinned vocab | `use_programs` | Engine-fixed | one token stream, no program-change tokens |
| Time signatures | pairs | meter | 4/* and 8/* ranges in vocab | pinned vocab | `use_time_signatures` | Engine-fixed | decoded time-signature events |
| Chords / rests / pedals / pitch-bends | flags | — | all off | pinned vocab | tokenizer | Engine-fixed | not generated |

Offline Hugging Face flags (`HF_HUB_OFFLINE`, `TRANSFORMERS_OFFLINE`) and the model-folder bookmark are process settings, not editor fields.

## Modes and precision

Only **offline CPU** caption-to-MIDI is supported. There is no streaming path, no Metal/CUDA catalog platform, and no quantized weight mix.

## Legacy jobs

Jobs stored before this change have no `params.text2midi` object. The adapter omits `--max-tokens` and `--temperature`, so `text2midi.py` keeps `max_tokens=512` and `temperature=1.0`. Retry of those songs therefore matches the previous runner invocation. Result metadata still records the effective `max_tokens` and `temperature` the runner used.

## Runner-boundary regression

`engine::text2midi::tests::forwards_a_non_default_max_token_count_to_the_runner` sends `text2midi.max_tokens = 768` (CLI default 512) and requires `--max-tokens` `768` while leaving `--temperature` off the argv.

Python `RunnerArgumentsTest.test_accepts_a_non_default_max_token_count` parses the same flag on the pinned script.

Frontend `text2midi.test.ts` reads nested `768` from frozen job params.

Editor, `GenerateRequest`, catalog `text2midi_options`, and DB persistence are owned by #287. Staging: [.cache/issue-258/288](../../.cache/issue-258/288/README.md).

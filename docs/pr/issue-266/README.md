# DiffRhythm 2 PEFT LoRAs

In the experimental Linux CUDA bundle, the model manager can install a pinned DiffRhythm 2 DiT PEFT adapter. The editor saves its revision and strength per job. The app checks every adapter matrix against the selected Safetensors checkpoint. The Python runner merges the matrices into the one-shot DiT instance before transferring the model to CUDA. [Pinned base checkpoint](https://huggingface.co/ASLP-lab/DiffRhythm2/tree/9aa15742e4889c0eb2e198db6fdab1facf1b6761)

## Local checks

The MixGRPO research adapter has 112 matched projection pairs. It was loaded into the actual pinned DiT on CPU with PyTorch and Transformers 4.47.1. With the same weights and input, the first attention query projection changed at strength 0.8. A fresh DiT instance produced byte-identical output to the original. The adapter publisher describes the limitations of the study. [Adapter revision and model card](https://huggingface.co/m-a-a-p/DiffRhythm2-MixGRPO-LoRA/tree/8e3f4d0c4b492e12029b88554ec926bd32750b3f)

| Projection test | SHA-256 prefix |
| --- | --- |
| Base | `cd6edf57e518` |
| Strength 0.8 | `362f6b4fd76f` |
| Fresh base | `cd6edf57e518` |

## Linux CUDA WAV acceptance

On Linux x64 with an NVIDIA GPU, [build the optional DiffRhythm 2 runtime and obtain the catalog models](../../qa/issue-131/README.md). Point the test at the extracted model directory and the runtime launcher next to its `DIFFRHYTHM2_RUNTIME.json`. The test verifies every base file against the catalog and downloads and verifies the pinned MixGRPO adapter before generation.

```sh
cargo build --manifest-path src-tauri/Cargo.toml --locked --bin music-engine-supervisor
MUSIC_LORA_QA_DIFF_MODELS=/absolute/path/to/models/diffrhythm2 \
MUSIC_LORA_QA_DIFF_RUNTIME=/absolute/path/to/diffrhythm2-synth \
MUSIC_ENGINE_QA_SUPERVISOR="$PWD/src-tauri/target/debug/music-engine-supervisor" \
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib \
  diffrhythm_lora_changes_wav_without_affecting_the_next_job -- --ignored --nocapture
```

The test enqueues seed-42 jobs in the order base, strength 0.8, base. It checks for mono WAV output, a change in the WAV with the adapter, and identical WAV hashes before and after the adapted job. The app keeps ACE-Step as the selected Studio model during all three jobs to verify that DiffRhythm uses the queued profile. The CUDA result is pending.

# DiffRhythm 2 PEFT LoRAs

In the experimental Linux CUDA bundle, the model manager can install a pinned DiffRhythm 2 DiT PEFT adapter. The editor saves its revision and strength per job. The app checks every adapter matrix against the selected Safetensors checkpoint. The Python runner merges the matrices into the one-shot DiT instance before transferring the model to CUDA. [Pinned base checkpoint](https://huggingface.co/ASLP-lab/DiffRhythm2/tree/9aa15742e4889c0eb2e198db6fdab1facf1b6761)

## Local checks

The MixGRPO research adapter has 112 matched projection pairs. It was loaded into the actual pinned DiT on CPU with PyTorch and Transformers 4.47.1. With the same weights and input, the first attention query projection changed at strength 0.8. A fresh DiT instance produced byte-identical output to the original. The adapter publisher describes the limitations of the study. [Adapter revision and model card](https://huggingface.co/m-a-a-p/DiffRhythm2-MixGRPO-LoRA/tree/8e3f4d0c4b492e12029b88554ec926bd32750b3f)

| Projection test | SHA-256 prefix |
| --- | --- |
| Base | `cd6edf57e518` |
| Strength 0.8 | `362f6b4fd76f` |
| Fresh base | `cd6edf57e518` |

The fixed-seed WAV acceptance run still requires the experimental Linux CUDA app and an NVIDIA GPU. The CPU check covers adapter loading and the projection calculation.

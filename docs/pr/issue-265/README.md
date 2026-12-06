# MusicGen Small LoRA verification

The app keeps the existing AudioCraft Small model, EnCodec and T5. Its one-shot CPU runner maps the adapter to the conditioner output projection, codebook embeddings and output heads, feed-forward blocks, and self/cross-attention projections. It merges the scaled update into the job's in-memory model.

- Base [facebook/musicgen-small](https://huggingface.co/facebook/musicgen-small/tree/4c8334b02c6ec4e8664a91979669a501ec497792).
- Adapter [ogbanugot/musicgen-small-lora-afrobeats](https://huggingface.co/ogbanugot/musicgen-small-lora-afrobeats/tree/a1d4f520944c398aaaef6c1b36b43fe474b06fda), Safetensors SHA-256 `8fa52a7b8b2827d965e7c559576a61bae81a2da432b1880320d234702c24d276`.
- All 249 targeted base tensors matched the official Transformers weights element for element after mapping them to the AudioCraft model.

Separate processes loaded the newly packaged native AudioCraft plugin on macOS arm64 with an empty `PATH`. They used seed 42, one second, and the same prompt and sampling settings. The files are 16-bit mono PCM at 32 kHz.

| Run | WAV SHA-256 |
|---|---|
| Before applying the adapter | `c35c30a2a12bea7f49fa5da7eec21083537782d2d2a516a081ef3e7411315c88` |
| Adapter at strength 0.8 | `96902c59a4ced3c01b180027fa7d149df1707268dfeb5d4a61704a6a0a33efb4` |
| Fresh base process after the adapter run | `c35c30a2a12bea7f49fa5da7eec21083537782d2d2a516a081ef3e7411315c88` |
| Adapter at strength 0 | `c35c30a2a12bea7f49fa5da7eec21083537782d2d2a516a081ef3e7411315c88` |

Use the optional Apple Silicon AudioCraft package from `npm run bundle -- --audiocraft`. Existing AudioCraft installations can still run base jobs. LoRA generation checks for a package with the MusicGen adapter module.

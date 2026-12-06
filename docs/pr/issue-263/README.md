# Stable Audio 3 LoRA verification

The pinned audio.cpp runner accepts GGUF packages and has no built-in Stable Audio LoRA loader. The application validates every adapter matrix against the selected GGUF, applies it to a private per-job copy, and runs that copy through the existing Metal runner. The checkpoint, tokenizer and codec in the user's model store are preserved. Strength zero skips preparation.

The manager treats Small Music, Medium and Small SFX as distinct bases. The tested adapters target Small Music and Medium. The manager supports PEFT LoRA and native Safetensors with embedded LoRA or row-wise DoRA metadata. Original Safetensors model profiles continue to generate from their base weights.

- Small Music [itslenoid/stable-audio-3-small-music-lofi-jazz-lora](https://huggingface.co/itslenoid/stable-audio-3-small-music-lofi-jazz-lora/tree/9915faaf1101cde9c09dc1d7c45f63e71c2a4cab) supplied 141 updates, including the seconds conditioner.
- Medium [motiftechnologies/stable-audio-3-maqam-lora](https://huggingface.co/motiftechnologies/stable-audio-3-maqam-lora/tree/3e1d9aa6fcb72a619b4ced00a240c5039f76daf0) supplied 168 DiT updates.

The live integration test downloaded and verified both adapters, saved the exact revisions in queued jobs, and used the selected job snapshots to prepare the native packages. On macOS arm64 Metal, the base WAV produced after each adapted result matched the original base WAV byte for byte. All runs used seed 42, eight steps, and the same two-second generation probe. The adapter strength was 0.8.

| Profile | Base and fresh base SHA-256 | Adapted SHA-256 |
|---|---|---|
| Small Music F16 | `77f74eb80e022db17232a7fc524fbfc7ab18dc161bd2764b390506b11fdc2c03` | `c28c717e1da42933cc8d85883d6ff7e830494cee3d441692ac7bb92243522dea` |
| Small Music Q8_0 | `5c3f0f0763fb111a8589d37ad039434b128c1f4bd401011ff6d6fcf77673878c` | `81865cdad56288ba7538984f150c2248941821c2b8e54fd69b16c3cecc1893f1` |
| Medium F16 | `205f2633a02d74e61b8415a5940564efe1a32eb26ba2de908f74a50bd24d747d` | `3d46231768da41e41b1329ccd93123f9d6030a65b68ccad817cf559b9946a9b6` |
| Medium Q8_0 | `759b8292f7363a280f6b67d35bb96f6709c26a6fdd884b82beaa31d37bb1e0d6` | `cc55983f51f43892a3822d02428535f02670eecdd272ceb9381486d40944d3c3` |

# HeartMuLa LoRA verification

The app validates Safetensors adapters against the installed 3B GGUF and applies them to the global backbone's attention projections. The original and Happy New Year variants have distinct identities even though their attention matrices have the same shapes.

- Original 3B [publisher checkpoint](https://huggingface.co/HeartMuLa/HeartMuLa-oss-3B/tree/08d8474addce81ccee5f7d3a67a639bfc1f3bce3) · [GGUF package](https://huggingface.co/audio-cpp/audio.cpp-gguf/blob/33120a4cfdf0d56786db934a03a093d4675de938/HeartMuLa-GGUF/heartmula-q8_0.gguf)
- Happy New Year 3B [publisher checkpoint](https://huggingface.co/HeartMuLa/HeartMuLa-oss-3B-happy-new-year/tree/41d4faafc5bde6990bf8505daa70840fb3c4a3e7) · [GGUF package](https://huggingface.co/themindstudio/HeartMuLa-GGUF/blob/b5e55eac99ff25f01608be9d2d978c00a2e8bf63/heartmula-q8_0.gguf)

The community trainer's adapter format uses the q, k, v and output projections in the 28 attention blocks. Its example describes trained weights but does not publish the checkpoint. The integration test uses separate deterministic rank-8 Safetensors fixtures for the pinned bases, with six output projections each. These fixtures demonstrate wiring and isolation. The comparison with a published trained adapter is still pending. [Community trainer](https://github.com/ryangroth5/heart-mula-lora/blob/main/scripts/train_lora.py)

The native Metal runner used seed 42, five seconds, eight codec steps and adapter strength 0.8. Each fresh base run reproduced its original base WAV. The source GGUF files matched the catalog SHA-256 digests before preparation.

| Profile | Base and fresh base SHA-256 | Adapted SHA-256 |
|---|---|---|
| Original 3B Q8_0 | `fbd4da46f0e27da935daf6558ca35f6af5bb4db969cf7d3da30fdc77e3822e6b` | `b818677cf2ff82c127b04242ad345c6955395278e13020a29da90d7ebeda5371` |
| Happy New Year 3B Q8_0 | `284f4cadb260ce8d79122524d7e7bf737b38358c09916a13130e2c5021b5138a` | `d3c4e715bb0abfc882bf2cb27972ed676e5c52601366c0418753a82e0040e736` |

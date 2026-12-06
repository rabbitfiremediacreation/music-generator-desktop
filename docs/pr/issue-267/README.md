# MiniMax-Music3 LoRA verification

The adapter manager identifies the language-model and DiT targets independently. The selected revision and strength travel with the job. The app binds every matrix against the selected Q4_0 component and prepares a private copy of that component. The existing runner options still select the expected file within the job's model directory. The other model components keep their pinned inputs.

| Target | Verified public adapter | Matching GGUF projections |
|---|---|---|
| Language model | [Terminus Research, checkpoint-250](https://huggingface.co/terminusresearch/minimax-music3-lm-lora-fiona-crapple/tree/3e983f6746ad05fa50cc62fd2d7440383967631e/checkpoint-250) | 252 attention and MLP projections |
| DiT | [MiniMax-Music3 Turbo LoRA](https://huggingface.co/cowWhySo/MiniMax-Music3-Turbo-MLX-LoRA/tree/26c94413b40fbb26ebd034a4d05f027f7429194f) | 216 projections after splitting fused QKV into three native projections |

Both adapters were compared against the headers of the [pinned audio.cpp GGUF package](https://huggingface.co/audio-cpp/MiniMax-Music3-GGUF/tree/46fe77f8bb395ccdbe797d784225f7b84866e7ce). The published adapter and model component SHA-256 values match the files used for validation.

A live test downloaded both adapters, checked each queued revision and target, and prepared both Q4_0 components. It compared 8 KiB from the first query projection before and after preparation. In both tests the other component resolved to the original file, and the original projection bytes matched the baseline after scratch cleanup.

| Target | Original projection sample SHA-256 | Adapted projection sample SHA-256 |
|---|---|---|
| Language model | `ee871db1edc716436e03ce3a680ae9c663914dd6894e3466150bc6ee39f68ded` | `efcb8d0fdc53c35f42b6002401a5de98efd1856d8496a21e4309413162dd39b5` |
| DiT | `d33b1515072886395fb6e6a4d35b8f31b0e84f11787246070c79cc6675a10623` | `c472a01f040458ceafb8f9cdd2ce084f504709f1096131aeb8725a3b5ec3f34f` |

A fixed-seed waveform comparison still requires the offline CUDA target. The original MiniMax release hold also remains active. [MiniMax base integration and release requirements](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/129)

## Native WAV acceptance

Provide all the catalog-pinned components and the native audio.cpp launcher at the MiniMax runtime pin. With the optional runtime path set, the hardware test verifies all the model files, downloads both adapters, and renders base, LM LoRA, DiT LoRA, and fresh-base WAVs at seed 42. The test exercises the engine directly while the catalog hold remains active. Run with `cuda` on Linux x64 for release acceptance, or use `metal` on Apple Silicon to validate the native adapter path locally.

```sh
cargo build --manifest-path src-tauri/Cargo.toml --locked --bin music-engine-supervisor
MUSIC_LORA_MINIMAX_BASE=/absolute/path/to/MiniMax-Music3-GGUF \
MUSIC_LORA_MINIMAX_NATIVE_RUNTIME=/absolute/path/to/audiocpp_cli \
MUSIC_LORA_MINIMAX_NATIVE_BACKEND=cuda \
MUSIC_ENGINE_QA_SUPERVISOR="$PWD/src-tauri/target/debug/music-engine-supervisor" \
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib \
  queues_and_applies_real_minimax_lm_and_dit_adapters -- --ignored --nocapture
```

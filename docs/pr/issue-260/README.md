# Negative prompts by runtime

| Profiles | Desktop runner and effective input |
| --- | --- |
| ACE-Step 1.5 Standard and XL | `lm_negative_prompt` goes to the LM request when audio-code planning is active and LM CFG is above 1. Remix, supplied audio codes and skipped LM bypass this request. [macOS and Linux pin](https://github.com/ServeurpersoCom/acestep.cpp/blob/b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253/src/pipeline-lm.cpp) · [Windows pin](https://github.com/ServeurpersoCom/acestep.cpp/blob/6013134c136d9fb4e970cf690e76925be9553da0/src/pipeline-lm.cpp) |
| Stable Audio 3 Small Music (Safetensors, Q8_0, F16), Medium (Safetensors, Q8_0, F16), Small SFX (Q8_0, F16) | `negative_prompt` supplies text to the negative branch of audio synthesis whenever float32 CFG is different from 1. The profiles use the Stable Audio foundation conditioning and guidance path for both weight formats. [audio.cpp 0.9.5 source](https://github.com/0xShug0/audio.cpp/tree/61c7838baf1f7f34769b5b7bd369c0d78edf9535/src/models/stable_audio) |
| Mimetic A0 Short Clips | `negative_conditioning` supplies text to the negative branch of audio synthesis above CFG 1. Both branches use the same start time and clip length. The checkpoint uses the T5 prompt in DiT cross-attention. [Model configuration](https://huggingface.co/micknoisemachine/mimetic-a0/blob/5f21e1807517cda2e6d72051cdb81dafc3931077/model_config.json) · [stable-audio-tools pin](https://github.com/Stability-AI/stable-audio-tools/blob/3241adba4fc2a85cf5b29d9eb68d42f40a28e820/stable_audio_tools/inference/generation.py) |
| HeartMuLa 3B and Happy New Year, all catalog precisions | The [audio.cpp 0.9.5 HeartMuLa loader](https://github.com/0xShug0/audio.cpp/tree/61c7838baf1f7f34769b5b7bd369c0d78edf9535/src/models/heartmula) provides tags and lyrics, with no free-text negative branch. |
| MuLaCover, all catalog profiles | The [audio.cpp 0.9.5 MuLaCover loader](https://github.com/0xShug0/audio.cpp/tree/61c7838baf1f7f34769b5b7bd369c0d78edf9535/src/models/mulacover) takes section tags and a reference recording. |
| YuE2 3B, all catalog precisions | [yue-plan and yue-synth at e646d52](https://github.com/ServeurpersoCom/yue2.cpp/tree/e646d5228911ae1b81ac2a261115a255848ce85f) condition on lyrics, style and score. The desktop path has no free-text negative branch. |
| Text2midi | The [desktop runner](../../../src-tauri/resources/text2midi/text2midi.py) sends one encoded prompt to the pinned f3245ee decoder. |
| Magenta RealTime 2 Small | The [694a545 runtime](https://github.com/magenta/magenta-realtime/tree/694a545e4ba0b88bf1150137b129582166d3e07f) accepts positive style conditioning through the desktop recorder. |
| MusicGen Small and MAGNeT Small 30s | The [72cb16f AudioCraft runtime](https://github.com/facebookresearch/audiocraft/tree/72cb16f9fb239e9cf03f7bd997198c7d7a67a01c) uses positive text and unconditional guidance in the shipped Python adapter. |
| DiffRhythm 2 | The [desktop 7804f82 runner](../../../scripts/desktop/diffrhythm2-runtime/runner.py) passes lyrics, a positive style embedding and a CFG strength. |
| MiniMax Music 3 | The [audio.cpp 0.9.4 pin](https://github.com/0xShug0/audio.cpp/tree/f7ac446fb75e594a6913c846bea6c85b637f6ac0) receives description and lyrics. The desktop runner's Flow and AR guidance controls accept only strengths. |

## Fixed-seed test on Apple Silicon

All runs used song seed 42, eight synthesis steps and the same positive description within each pair. ACE-Step used LM seed 42. The active scales were 2 for ACE-Step LM, 3 for Stable Audio and 6 for Mimetic. The disabled scale was 1 for every comparison. The table shows SHA-256 prefixes of generated WAV files.

| Runner and model | Active, empty | Active, filled | Disabled, empty and filled |
| --- | --- | --- | --- |
| ACE-Step SFT Q8_0, 4B Q8_0 LM | `c77006b4bf0c` | `575b70cf4342` | `174f693fc8ac` |
| Stable Audio Small Music F16 | `bad00eaa9497` | `169bc54ff7f8` | `79337dc40978` |
| Stable Audio Small Music Q8_0 | `915c2b4a9746` | `0f766cfa92e8` | `b59f83ff6f6b` |
| Stable Audio Medium F16 | `b68b2f1f4ae0` | `12433ad32e55` | `45848a04737c` |
| Stable Audio Medium Q8_0 | `cc5817896679` | `e7045a918f71` | `fbef7f81a138` |
| Stable Audio Small SFX F16 | `e9040fe98fdf` | `b90c25f4c271` | `dc4f5c29a70b` |
| Stable Audio Small SFX Q8_0 | `91c8197da3f6` | `427eb7a8227b` | `eebe8a4c1671` |
| Mimetic A0 FP16 | `933cfbb85012` | `55fb935b47e8` | `edcaf5860a8a` |

The editor and request tests cover all eight Stable Audio profiles, including the two Safetensors profiles. The native renders above use the verified public GGUF files. The app tests also cover hiding the ACE-Step field when LM planning is bypassed and preserving the negative prompt when a saved Mimetic clip is reopened.

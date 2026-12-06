# YuE2 LoRAs

Select a YuE2 3B profile in **Settings → Music generation → Add model** and open **LoRA** to discover YuE2 Safetensors adapters. The manager reads the tensor header and identifies AR, NAR and combined AR + NAR targets. It verifies the pinned files on download and checks their matrices against the selected GGUF when a job is queued.

Studio displays the target next to each installed adapter. Selecting an AR-only adapter makes a separate NAR selection and strength available. A combined adapter file uses one common strength. Adapter entries reach `yue-synth`, which runs AR semantic generation and NAR acoustic synthesis. The separate `yue-plan` process prepares the instrumental ABC score with its own planner checkpoint. [Pinned YuE2 native implementation](https://github.com/ServeurpersoCom/yue2.cpp/tree/e646d5228911ae1b81ac2a261115a255848ce85f)

## Verification

The live integration test downloaded the two published adapters, checked their matrices against YuE2 3B BF16 and verified that the queue held AR at 0.6 and NAR at 0.8. The publisher does not list a separate license for these adapter files. [Test adapter revision](https://huggingface.co/monsterovich/yue2-keygen-music-lora/tree/c1ff6ec5b3907673ece0d245725addce340082ed)

Native Apple Metal renders used the same YuE2 3B BF16 checkpoint, seed 42, LM seed 42 and eight steps. The logs reported 196 changed AR matrices and 198 changed NAR matrices when the respective adapter was enabled. The native render tests used strength 0.8 for each enabled adapter.

| Render | WAV SHA-256 prefix |
| --- | --- |
| Before applying adapters | `92291d2ea9d6` |
| AR | `65372b102e18` |
| NAR | `005b0c9542bf` |
| AR + NAR | `53172b4e8bd3` |
| After disabling both adapters | `92291d2ea9d6` |

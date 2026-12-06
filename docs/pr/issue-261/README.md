# ACE-Step PEFT LoRAs

In Settings, open **Music generation → Add model → LoRA**. Search Hugging Face by name or enter a repository URL. Select a model whose DiT family matches the adapter before downloading. The editor offers verified adapters under **Advanced → Synthesis** and saves the chosen Hub revision and strength per job.

The supported layout consists of `adapter_model.safetensors` and `adapter_config.json`. The adapter must declare its ACE-Step 1.5 DiT family. Standard and XL checkpoints and the BASE, SFT and Turbo families match independently. Some publishers, including the test adapter's publisher, specify the model family without a training revision. The dialog displays that state. Before queuing, the app checks each adapter matrix against the selected GGUF. The native loader applies the adapter to the DiT. [Pinned native loader](https://github.com/ServeurpersoCom/acestep.cpp/blob/b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253/src/adapter-merge.h)

## Local regression checks

The live integration test downloaded the adapter at revision `cdc50b6a5a4a384d387dd91adfe47cd10f94aebb`, verified both artifacts and checked the queued revision and strength. Admission rejected the same adapter for a BASE model. [Test adapter](https://huggingface.co/TTS-AGI/acestep-vocals-lora/tree/cdc50b6a5a4a384d387dd91adfe47cd10f94aebb/variants/D_sft2b_r128)

On Apple Silicon, three consecutive requests used the same `ace-server` process, ACE-Step SFT Q8_0, seed 42, saved audio codes and eight synthesis steps. WAV SHA-256 prefixes show the difference at strength 0.8 and the byte-identical result after disabling the adapter.

| Render | WAV SHA-256 prefix |
| --- | --- |
| Before selecting the adapter | `c77006b4bf0c` |
| With the adapter at 0.8 | `c6b842a53645` |
| After disabling the adapter | `c77006b4bf0c` |

The engine logged 192 merged pairs. Windows packaging also probes Unicode adapter paths and the mapped Safetensors payload on its native runner.

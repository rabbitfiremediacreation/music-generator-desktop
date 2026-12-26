---
title: Use LoRAs
description: Shape the sound of a model with small additional weights.
sidebar:
  order: 2
---

A LoRA is a small add-on that steers a model towards a sound, such as a genre. From version 0.4.0, you download LoRAs in the model manager and set their strength for each song.

## Download and use

1. Open the model manager with **Choose models** in the studio.
2. Pick a reviewed suggestion or search Hugging Face.
3. Read the license and notes and download the LoRA.
4. Select it in the form and set its **strength**.

Start with a medium strength. If the song sounds distorted or ignores your description, lower it.

:::caution[ACE-Step on the Mac]
In version 0.5.0, the engine can crash on Macs with Apple silicon if you use a LoRA with ACE-Step in `Q4_K_M`, `Q5_K_M` or `Q6_K`. In the model manager, choose `Q8_0` or `BF16` under **Quantization** instead. A fix is planned for the next version.
:::

## Which models fit?

- **ACE-Step 1.5** in the studio and in Remix
- **YuE2 3B**, **HeartMuLa 3B** and **Stable Audio 3**
- **ACE Music v1 Flash** from version 0.5.0, with your own files only, see below
- **MusicGen Small**, only in the Dev and Nightly versions for Apple Silicon

A LoRA only fits the model it was trained for. The app checks this before it queues the job.

## Own LoRAs for ACE Music v1 Flash

This works from version 0.5.0. The app neither offers nor downloads LoRAs for Flash. You add your own:

1. With a Flash model selected in the studio, open **Advanced** and click **Manage** next to **LoRA**.
2. Use **Choose file** for a `.safetensors` file or **Choose folder** for a PEFT folder. An `adapter_model.safetensors` always needs the `adapter_config.json` next to it. On a Mac, choose the folder in that case.
3. Close the window, select the LoRA in the form and set its strength, up to 2.

You find the same list in the model manager when you select a Flash variant and open **LoRA**.

Only standard LoRAs for the language model of Flash fit. A new ending, an extension or another quality needs the same LoRA and strength as the song itself.

Only use LoRAs you have the rights to. The license of Flash forbids imitating real artists without their consent.

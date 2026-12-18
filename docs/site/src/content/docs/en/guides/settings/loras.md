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

## Which models fit?

- **ACE-Step 1.5** in the studio and in Remix
- **YuE2 3B**, **HeartMuLa 3B** and **Stable Audio 3**
- **MusicGen Small**, only in the Dev and Nightly versions for Apple Silicon

A LoRA only fits the model it was trained for. The app checks this before it queues the job.

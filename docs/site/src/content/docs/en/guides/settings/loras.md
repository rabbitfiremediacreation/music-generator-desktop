---
title: Use LoRAs
description: Shape the sound of a model with small additional weights.
draft: true
sidebar:
  order: 2
  badge: "0.4.0"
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
- On Apple Silicon also **YuE2 3B**, **HeartMuLa 3B**, **Stable Audio 3** and **MusicGen Small**

A LoRA only fits the model it was trained for. The app checks this before it queues the job.

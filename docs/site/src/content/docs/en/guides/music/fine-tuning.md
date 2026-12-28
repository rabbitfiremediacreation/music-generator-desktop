---
title: Fine-tuning
description: Use length, tempo, iterations, variance, key and seed in Music Generator Desktop.
sidebar:
  order: 3
---

You don't need any of this to get started. When you want more control, **Length** and **BPM** are right in the form, and the rest is under **Advanced**. This page describes ACE-Step. Other models show their own controls.

| Setting | What it does | Good starting value |
| --- | --- | --- |
| **Length** | 10 seconds to 10 minutes. Long songs need a lot of time and memory. | 0:30 for a test, 1:30 for a song |
| **BPM** | The tempo. At the far left, the model decides. | Auto |
| **Iterations** | Computing steps for the sound. More steps take longer. | 80 with a graphics card, 30 at most on the CPU |
| **Variance** | Low stays close to your description, high is freer, too high falls apart. | 0.85 |
| **Key** and **Time signature** | Suggest a direction. | Auto |
| **Seed** | Starting value for the randomness. | empty |

The app remembers length, BPM, iterations, variance and versions for the next launch. The note icon **New Song…** in the title bar brings back the defaults. It also clears the title, prompt, style and lyrics.

More controls for experienced users are under **Advanced → Synthesis**, such as **Shift**, **DCW**, **Latent Shift** and **Latent Rescale**. From version 0.6.0, the info button next to each one explains what it does and which value is the default.

## Repeat a result

If **Seed** is empty, every attempt sounds different. A fixed seed with the same input gets you very close to an earlier result. The model and app version must be the same too. It is not always fully identical.

To compare on purpose, set a seed, change a single setting and listen to both versions one after the other.

## When the CPU does the work

Without a suitable graphics card, the app uses the CPU. The slider turns red from 30 iterations, and above 30 the app asks first. **Start with 30** is usually the right choice. Decide what happens in future under **Settings → Generation → Behavior at high CPU iteration counts**.

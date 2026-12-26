---
title: Vocals with your own voice
description: Make a vocal track in the mixer sound like your own voice.
draft: true
sidebar:
  order: 6
  badge: "0.5.1"
---

In the mixer, you can make a separated vocal track sound like your voice. Melody and lyrics come from the existing track. This works on Macs with Apple silicon and on Windows x64.

The feature is experimental and off by default. It has only been tried with short pieces on a Mac, and not on Windows yet.

:::caution[Only with permission]
Only use your own voice or one for which you have the person’s permission. You confirm this with every import.
:::

## What you need

- A [song separated into tracks](../separate/), up to ten minutes long
- The current **audio.cpp** engine. If it is missing, the dialog takes you to the settings.
- A voice and the matching model. The app does not include any voices.

| Voice | File | First download |
| --- | --- | --- |
| Recording | Audio file in which only you sing or speak, at least 8 seconds | SoulX-Singer, 1.59 GB |
| Trained RVC voice (v1 or v2) | `.pth`, and the `.index` if there is one | two base models, 353 MiB |

The app uses up to 15 seconds of a recording. The less reverb and noise it contains, the closer the result gets. Your voice stays on your computer.

For the recording model, the provider does not say where the singing used for training comes from or whether it was allowed to use it. The app tells you this before the download.

## Change the voice

1. Under **Settings → Labs**, turn on **Vocals with your own voice** and click **Save**.
2. Open the song in the [mixer](../mixer/) and choose **Change voice (Labs)**.
3. Import your file under **Import your own voice** and download the model the app offers.
4. Choose the **Voice**, the **Vocal track** and, if needed, the **Pitch in semitones**.
5. Click **Create new track**.

The result is a new track. The original stays unchanged and is muted in the mix. To compare, convert the same track with other voices.

## If it does not sound right

- **Noise:** Leftovers of other instruments in the vocal track turn into audible errors.
- **Unclear words:** This happens, even with a clean recording.
- **Wrong range:** If your voice is much higher or lower than the original, change the pitch.

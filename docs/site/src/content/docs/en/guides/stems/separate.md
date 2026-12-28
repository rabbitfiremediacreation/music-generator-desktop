---
title: Separate a song into stems
description: Extract vocals, drums, bass and other instruments from a recording.
sidebar:
  order: 1
---

Music Generator splits a recording into individual stems such as vocals, drums, bass and accompaniment. This works with library songs and your own files on Apple Silicon, Windows and Linux.

## Set it up once

Starting with version 0.6.0, you can use **HTDemucs** and **HTDemucs 6s** with standard settings without Python or PyTorch.

1. Open **Settings → Models → Engines** and install **audio.cpp** if the package is missing.
2. Open **Separation models → Add model** and install **HTDemucs** for vocals, drums, bass and the remaining accompaniment. **HTDemucs 6s** also separates guitar and piano. Piano is experimental.

On **Windows and Linux (x64)**, audio.cpp runs on the CPU. Separation takes longer than with PyTorch. If you already have PyTorch installed, it stays the default, including CUDA installations. On **Apple Silicon**, audio.cpp uses Metal. With both engines installed on your Mac, you can change the default under **Separation models**.

Custom settings and [MVSep Mega 53 with up to 53 stems](../mega-53/) require PyTorch. On Windows and Linux, install [Python 3.12](https://www.python.org/downloads/) first. Then install the **Demucs runtime** under **Engines**. With a compatible NVIDIA card, you can install CUDA there.

With both engines installed, you can switch engines for a single job in the separation wizard. If audio.cpp fails, the installed PyTorch runtime takes over. The project list shows the switch and which device PyTorch used.

## Separate

1. Choose **••• → Separate into stems** on a song. For your own files, click **Stem projects** above the library and then **New separation**.
2. Check the **Audio sources**. You can import WAV, MP3, FLAC, M4A and OGG up to 60 MiB.
3. Choose the **Separation goal**.
4. Name the **Output project** and click **Queue separation**.

![Separation wizard with model, goal and the selected output stems.](../../../../../assets/screenshots/manual/en/stem-wizard.webp)

When the separation is done, the song menu shows **Mixer**. Use it to [mix the stems](../mixer/).

## Which goal?

| Separation goal | Result |
| --- | --- |
| **Multiple instruments** | All stems of the model, ideal for mixing |
| **Vocals and instrumental** | Two stems, for example for karaoke |
| **Isolate vocals** | Only the voice |
| **Instrument and remaining accompaniment** | One instrument and the rest |

The **Reconstruction difference** contains whatever was not assigned to a stem. Leave it on and all stems together add up to the original again.

## Listen first

**Preview separation** is worth it for long songs. It processes up to twelve seconds from a position you choose. The result can sound slightly different from the full separation.

## What to expect

The stems are estimates. Faint traces of other instruments are normal. Use [repair](../repair/) to remove individual noises.

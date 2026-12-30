---
title: Separate a song into stems
description: Extract vocals, drums, bass and other instruments from a recording.
sidebar:
  order: 1
---

Music Generator splits a recording into individual stems such as vocals, drums, bass and accompaniment. This works with library songs and your own files on Apple Silicon, Windows and Linux.

## Set it up once

From version 0.6.0, you can separate with **HTDemucs** and **HTDemucs 6s** without Python or PyTorch:

1. Open **Settings → Models → Engines** and install **audio.cpp**. If you already have it, update it when an update is offered.
2. Open **Separation models → Add model** and install one of these models:
   - **HTDemucs** separates vocals, drums, bass and the remaining accompaniment.
   - **HTDemucs 6s** also separates guitar and piano. Piano is experimental.

On a Mac with Apple silicon, audio.cpp runs on the graphics unit. On Windows and Linux (x64), it only uses the CPU for separation and takes longer than PyTorch.

For [MVSep Mega 53](../mega-53/) with up to 53 stems and for your own settings, [you need PyTorch](#when-you-need-pytorch).

## Separate

1. Choose **••• → Separate into stems** on a song. For your own files, click **Stem projects** above the library and then **New separation**.
2. Check the **Audio sources**. You can import WAV, MP3, FLAC, M4A and OGG up to 60 MiB.
3. Choose the **Separation goal**.
4. Name the **Output project** and click **Queue separation**.

![Separation wizard with model, goal and the selected output stems.](../../../../../assets/screenshots/manual/en/stem-wizard.webp)

When the separation is done, the song menu shows **Mixer**. Use it to [mix the stems](../mixer/).

The app does not accept some rare WAV variants such as RF64 or ADPCM. Save them as PCM WAV first.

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

## When you need PyTorch

Also install the **Stem separation runtime** under **Settings → Models → Engines** if you want to

- separate with **MVSep Mega 53**,
- set your own values under **Advanced settings** in the wizard or
- separate faster on Windows or Linux.

On Windows and Linux, first install [Python 3.12](https://www.python.org/downloads/) and restart the app. With a compatible NVIDIA card, you can also choose **Install CUDA 12.8** there. On the Mac, you do not need Python of your own.

If both engines are installed, PyTorch is the default. In the wizard, you can choose a different **Separation engine** for each separation with standard settings. On the Mac, you can also change the default: under **Settings → Models → Separation models** with **Default separation engine**.

If audio.cpp fails, the installed PyTorch takes over. The project list shows the switch.

## Keep working without an engine

You only need an engine for the separation itself. In finished projects, you can add or replace tracks, save mixes and export them without one.

## What to expect

The stems are estimates. Faint traces of other instruments are normal. Use [repair](../repair/) to remove individual noises.

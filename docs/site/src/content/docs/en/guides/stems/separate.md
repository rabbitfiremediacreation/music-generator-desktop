---
title: Separate a song into stems
description: Extract vocals, drums, bass and other instruments from a recording.
sidebar:
  order: 1
---

Music Generator splits a recording into individual stems such as vocals, drums, bass and accompaniment. This works with library songs and your own files on Apple Silicon, Windows and Linux. Intel Macs are not supported.

## Set it up once

1. Windows and Linux only: install [Python 3.12](https://www.python.org/downloads/).
2. Open **Settings → Models → Engines** and install the **Demucs runtime**.
3. Open **Separation models → Add model** and install one of these models:
   - **HTDemucs** separates vocals, drums, bass and the remaining accompaniment.
   - **HTDemucs 6s** also separates guitar and piano. Piano is experimental.
   - **MVSep Mega 53** separates [up to 53 stems](../mega-53/).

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

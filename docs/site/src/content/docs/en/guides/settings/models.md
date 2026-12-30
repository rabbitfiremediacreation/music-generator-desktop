---
title: Engines and models
description: Install engines, choose music models and free up storage.
sidebar:
  order: 1
---

An **engine** is the program that does the computing. A **model** holds what has been learned. You need both. The wizard sets up ACE-Step on the first launch. That is enough for most songs.

## What you really need

You need exactly one music model. Everything else is optional, for example models for song titles, images, covers and stems. From version 0.5.1, the app says so too: under **Settings → Models**, each model page tells you what its models are for and whether you need one.

## Install another engine

Open **Settings → Models → Engines** and click **Install**. When there is a new version, the button says **Update**. If the engine of a model is out of date, the model picker points this out too: “An update is available for this model’s engine.” **Engines** takes you straight to the update. You can still create songs until then.

![Engine management with installed and available engines. Versions and sizes are sample values.](../../../../../assets/screenshots/manual/en/settings-engines.webp)

| Engine | Used for | Runs on |
| --- | --- | --- |
| **ACE-Step** | Songs with vocals, instrumentals, remixes | macOS, Windows, Linux |
| [**ACE Music v1 Flash**](../flash/) | Songs with vocals, instrumentals, rework through the score | Apple Silicon with 16 GiB RAM or more, Linux with NVIDIA and 7.5 GiB of graphics memory or more. Not on Windows for now |
| **YuE2** | Songs with vocals | Apple Silicon with 16 GiB RAM or more, Windows and Linux with 8 GB of graphics memory or more |
| **audio.cpp** (HeartMuLa, Stable Audio 3, MuLaCover) | Vocals, instrumentals, sound effects, remixes, from version 0.6.0 also [separating stems](../../stems/separate/) | Apple Silicon with 16 GiB RAM or more, Windows and Linux with 6 GB of graphics memory or more. For separating stems, the CPU is enough there |
| **Mimetic A0** | Short clips | Apple Silicon with 16 GiB RAM or more |
| **Text2midi** | MIDI files | Apple Silicon, Windows and Linux with 8 GB RAM or more |

Larger models need more memory. HeartMuLa, for example, needs at least 24 GiB RAM on a Mac or 12 GB of graphics memory. On Windows and Linux, none of these models except ACE-Step has been tested on real graphics cards yet. If a model needs more graphics memory than you have, the model picker says how much it needs and how much your computer has.

## Add a model

1. Open **Settings → Models → Music generation** and click **Add model**.
2. Choose a model family on the left. Size, estimated memory and license are on the right.
3. Click **Download and use**.

From version 0.5.1, the list also shows models whose engine is still missing. One click on **Download and use** then installs the engine first and downloads the model after that, so you do not have to install the engine yourself. For models whose files you have to get yourself, the button installs only the engine.

**ONE** stands for Open Native Engines, our own engines without Python. If a model has several engines, the app recommends these from version 0.5.1. So far this applies to ACE Music v1 Flash [on a Mac](../flash/#two-engines-for-the-mac).

From version 0.5.1, the list has two parts: **Music models** are for songs and instrumental music. **Special models** are extras, for example for sound effects or MIDI notes. When the app recommends a model, it also gives the reason, for example: “Fits your RAM (16 GiB).”

Read the license if you plan to publish your music. Some models are free for non-commercial use only.

## Switch models

Use the **Models** selection right in the studio. **Standard** is faster. **XL** sounds better according to its developers, but takes about twice as long and needs more memory. XL only appears if your computer has enough of it.

**Stable Audio 3 Small SFX** creates sound effects from 1 to 60 seconds. Turn them on under **Settings → Labs** first.

## Expert Mode

Expert Mode unlocks all variants: Turbo models, other language model sizes and smaller or more precise versions (quantizations). Turn it on under **Settings → General → App settings** and click **Apply Expert Mode**.

Some other models need Expert Mode too, for example **MuLaCover** and MusicGen. From version 0.5.2, the list of installed models says so. Before that, only the **Use selection** button was missing.

Turbo models need different iteration counts. Click **Apply recommended steps** in the model window.

## Download gated models

Some models on Hugging Face require you to sign in. Accept the terms there, create a read token and enter it under **Settings → General → App settings**.

## Verify copied models

Version 0.5.0 and later: If you copied models to another place yourself, they are missing from the **Models** selection at first. A hint in the studio takes you to the list of installed models. Click **Verify** next to the model there. The app only reads the existing files and downloads nothing. This can take a few minutes for large models.

If a file is damaged or missing, the app tells you its name. Nothing is deleted.

## Free up storage

**Music generation** shows how much space each model uses and lets you delete it. You can only delete the active model after switching to another one. Your songs are kept.

Detailed technical information is in the [model overview on GitHub](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.5.2/README.md#engines-und-voraussetzungen-in-052) (in German).

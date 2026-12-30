---
title: Troubleshooting
description: Solutions for common problems with Music Generator Desktop.
sidebar:
  order: 1
---

## Generating takes very long

- Check **Compute** at the top right. If it says **CPU**, your graphics card is not being used. Update the graphics driver and restart the app.
- Use shorter songs, fewer versions and 30 iterations at most.
- Use **Standard** instead of **XL**.

## CUDA does not start

If the NVIDIA driver is installed and CUDA still does not start on Windows, restart the computer first. If that does not help, update the driver.

## The song stops with a timeout

Raise **Timeout (min.)** under **Settings → Generation** and click **Retry** on the song.

## There is not enough memory

Close other programs, shorten the song or choose a smaller model. Expert Mode offers smaller quantizations.

## The song sounds distorted

Under **Settings → Models → LLM - Text**, set **Language model runs on** to **CPU only**. Sound generation still uses the graphics card.

## A model cannot be selected

- Is the matching [engine](../../settings/models/) installed?
- Is there enough memory? Otherwise the app hides **XL**.
- Does it say that Expert Mode is required? Turn it on or choose **Use recommended selection**.

## ACE Music v1 Flash is missing from the selection

- **Windows:** Flash is not available for now. [#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502) explains why.
- **Mac:** Flash needs an Apple chip and at least 16 GiB of memory, or 24 GiB with the engine by ACE Music.
- **Linux:** Flash needs an NVIDIA card with at least 7.5 GiB of graphics memory.
- Have you accepted the license and installed the runtime? [Set up Flash](../../settings/flash/) explains how.

## The extension stays silent

On Windows and Linux, this happens with older graphics cards such as a GTX 1060. Turn on **Support for older or smaller graphics cards** under **Settings → Labs** and extend the song again. Otherwise leave the switch off: on other cards, it can make songs stutter or sound unintelligible.

If the new part still stays silent, or if you use a Mac, [report the problem](../report-problem/) with your graphics card and app version.

## A download fails

Check your internet connection and free space and start the download again. It continues where it stopped. If Hugging Face denies it, you need a [token](../../settings/models/#download-gated-models).

## The microphone does not work

Allow access in the system settings:

- **macOS:** **Privacy & Security → Microphone**
- **Windows:** **Privacy & security → Microphone**

Then restart the app. Hold the button for at least five seconds.

## Stems cannot be separated

- From version 0.6.0, **audio.cpp** must be installed and up to date under **Settings → Models → Engines**. That is enough for **HTDemucs** and **HTDemucs 6s**.
- For your own settings and MVSep Mega 53, you need the [Stem separation runtime with PyTorch](../../stems/separate/#when-you-need-pytorch) there.
- On Windows and Linux, this runtime needs **Python 3.12**. Restart the app after installing Python.
- Does separating take very long on Windows or Linux? audio.cpp runs on the CPU there. PyTorch is faster.

## The phone cannot find the computer

- Are both devices on the same Wi-Fi? Guest networks often keep devices apart.
- Allow Music Generator in your computer's firewall.
- Does the computer have a new address? Turn phone access off and on again.
- If the app reports a busy port, quit the other program using port 8767 or 8768.

## A folder is not available

Connect the drive and restart the app. On a Mac, select the folder again under **Settings → Library & export** if needed.

## Find logs and get help

The easiest way is **Save logs** under **Settings → Report a problem**, see [Report a problem](../report-problem/#save-the-logs). You get all logs as a ZIP file.

The [data folder](../../installation/update/#back-up-your-data) contains a `logs` folder:

| File | Content |
| --- | --- |
| `desktop.log` | The app in general |
| `ace-server.log` | Sound generation with ACE-Step, with device and start switches |
| `stem-separation.log` | Stem separation |
| `export.log` | Export |

If you cannot find a solution, **Settings → Report a problem** prepares a template for GitHub. [Report a problem](../report-problem/) explains how. Logs can contain folder names and lyrics. Read through them before you attach them.

---
title: Set up ACE Music v1 Flash
description: Install the optional engine ACE Music v1 Flash, understand its license and remove it again.
sidebar:
  order: 7
---

**ACE Music v1 Flash** is an additional music model by [ACE Music](https://acemusic.ai). It writes a score first and then records the song. It runs only on your computer. ACE-Step and the other engines stay as they are, and the app downloads no model files until you accept the license.

See [Songs with ACE Music v1 Flash](../../music/flash/) for what you can do with it.

## Does it run on your computer?

| System | Variant | Minimum | Model |
| --- | --- | --- | --- |
| Linux x64 with NVIDIA | INT4 | 7.5 GiB graphics memory, 15 GiB RAM | 8.6 GB |
| | INT8 | 9.5 GiB graphics memory, 15 GiB RAM | 9.3 GB |
| | BF16 | 22.5 GiB graphics memory, 23 GiB RAM | 10.6 GB |
| Mac with Apple silicon | MLX 4-bit | 16 GiB RAM with Native MLX, 24 GiB with the engine by ACE Music | 10.9 GB |
| | MLX 8-bit | 32 GiB RAM | 11.8 GB |

The app recommends the smallest variant that fits. The runtime is an extra one-time download: about 230 MB on a Mac and about 3.9 GB on Linux.

- **Linux:** Flash has not been tested on real NVIDIA cards yet. Your feedback in [#412](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/412) helps us.
- **Windows:** not for now. Microsoft Defender reported the publisher’s service that Flash runs on as a threat. We are looking into why in [#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502). Until then, Flash is not available on Windows.
- **Not supported:** Intel Macs and graphics cards by AMD and Intel.

## Install

1. Open **Settings → Models → Music generation** and click **Add model**.
2. Choose **ACE Music v1 Flash** and a variant.
3. Click **Review license and install**.
4. Read the license, tick the box and click **Agree and install**.

You can cancel the download and continue later. After that, new songs need no internet connection.

## Two engines for the Mac

| | ACE Music v1 Flash | ACE Music v1 Flash · Native MLX |
| --- | --- | --- |
| Made by | ACE Music | us, without Python, part of **Open Native Engines (ONE)**, **experimental** |
| RAM | 24 GiB or more | 16 GiB or more |
| Download | about 230 MB | about 14 MB |
| Extend songs | no | yes |

The app recommends **Native MLX** on a Mac and marks it with **ONE**. Choose it under **Add model**, and the app installs the engine as well. If you have already set up the engine by ACE Music, it stays and you can keep using it.

It uses the same model files, so you only download them once. Each engine can only make a new ending for its own songs. Only the experimental engine can extend songs, and also only its own. Songs of the official engine can be [continued with ACE-Step](../../music/flash/#extend-with-ace-step).

ACE Music neither made nor checked the experimental engine. Its songs can differ from those of the official engine, even with the same seed. With the engine package of 0.6.0, some seeds result in a different song than before. Existing audio files stay unchanged.

So far it has been tested on two Macs:

- **M5 Pro with 64 GB**
- **M1 Pro with 32 GB:** only the engine itself with 4-bit and 8-bit, not the finished app yet. With the model already loaded, a song of 74 seconds took about 3 minutes.

Other Macs and macOS before 26.2 have not been tested yet.

## Save memory with Native MLX

Under **Settings → Models → Engines**, unfold **ACE Music v1 Flash · Native MLX** below the table. The section appears once the experimental engine is installed.

- **DiT precision:** `BF16` is the default, or `8-bit` on Macs with less than 24 GiB of memory. `8-bit` and `4-bit` need less memory for the part that turns the written music into sound. **Even with the same seed, a different song can result.**
- **Low VRAM:** keeps only the parts of the model in memory that are computing. Preview, pause and resume still work. In return, every song loads the models again and takes longer, also after a pause. A change applies from the next song. On Macs with less than 24 GiB, Low VRAM is always on.

A new precision applies to new songs. A new ending, an extended song and another quality keep the one of the original. **ⓘ Recording details** show what was used. MCP and phone access follow the desktop settings.

The language model, drafter and text encoders use 4-bit or 8-bit, depending on the variant you choose as the model.

With this engine, the app offers **MLX 4-bit** from 16 GiB of memory. This has not been tested on a Mac with 16 GB yet, the limit follows from measurements on larger Macs. **MLX 8-bit** still needs 32 GiB.

On an M5 Pro, test songs of about 60 s needed up to 11.1 GB with the 8-bit variant. With `8-bit` it was 9.8 GB, with `4-bit` 9.1 GB and with Low VRAM 6.4 to 7.1 GB. Low VRAM did not change the result.

On an M1 Pro with 32 GB, the engine without the app needed 9.5 GB for a song of 60 s with the 4-bit variant and Low VRAM, and 8.2 GB with `8-bit`. An instrumental of almost 10 minutes needed 9.8 GB. Other Macs have not been measured.

## Use your own LoRA

Flash takes a LoRA of your own from your computer, as a `.safetensors` file or a PEFT folder. [Here is how to add it](../loras/#own-loras-for-ace-music-v1-flash).

- **What fits:** standard LoRAs for the language model of Flash. The app rejects DoRA and LoRAs for the sound part, ACE-Step or YuE2.
- **Strength:** up to 2, the default is 1.
- **Saved with the song:** The song details show name and strength, **ⓘ Recording details** the full checksum. If the LoRA is missing later, the app tells you and does not continue without it.
- **Delete** only removes the copy in the app, your original file stays. It only works once no waiting song needs the LoRA.

![The “Manage Flash LoRAs” window with file and folder buttons, the rights notice and two sample LoRAs.](../../../../../assets/screenshots/0.5.0/flash-loras-en.webp)

*0.5.0 development build with sample data.*

This has not been tested with fully trained LoRAs or on NVIDIA cards yet.

## The license in brief

Only the full text is binding. The app shows it before you agree.

- **Publish and sell:** You may do both with your music under the terms of the license. ACE Music claims no rights in it, but does not promise that it is unique or free of third-party rights.
- **Your inputs:** You need the rights to lyrics, scores and other material. Do not imitate identifiable artists without their prior consent.
- **Revenue above USD 500,000 in twelve months:** You must notify ACE Music and then need a separate license (Section 4.2). Affiliates count too, and so may business customers.
- **AI training:** The results must not train or improve other AI models. The license text lists a few exceptions.
- **Keep the access to yourself:** Use Flash through [phone access](../phone/) and [MCP](../mcp/) only for yourself. Offering Flash to others as a service needs a separate license from ACE Music. Section 4.3 lists the few exceptions.

You can only agree in the dialog of the desktop app. Until then, the app also refuses Flash through the phone and MCP. It stores your agreement only on this computer.

## Manage and remove

Open **Settings → Models → Engines** and click **Manage** next to ACE Music v1 Flash:

- **Verify** and **Repair** help when files are missing or damaged.
- **Remove runtime** deletes the runtime. This only works once no Flash songs are left in the queue.
- **Delete intermediate results** frees space. Existing Flash songs can then no longer be extended or get a new ending. The quality of songs from 0.5.2 or older can then no longer be [raised](../../music/flash/#raise-the-quality-later) either.
- **Reset agreement** locks Flash until you accept the license again.

Remove the experimental engine in the **MLX** row of the same table.

Delete the model files under **Music generation**. Each variant is listed once there, even if both engines use it. If you delete it, both engines lose it. Your finished songs always stay.

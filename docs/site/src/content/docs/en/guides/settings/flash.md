---
title: Set up ACE Music v1 Flash
description: Install the optional engine ACE Music v1 Flash, understand its license and remove it again.
draft: true
sidebar:
  order: 7
  badge: "0.5.0"
---

**ACE Music v1 Flash** is an additional music model by [ACE Music](https://acemusic.ai). It writes a score first and then records the song. It runs only on your computer. ACE-Step and the other engines stay as they are, and the app downloads nothing until you accept the license.

See [Songs with ACE Music v1 Flash](../../music/flash/) for what you can do with it.

## Does it run on your computer?

| System | Variant | Minimum | Model |
| --- | --- | --- | --- |
| Windows and Linux x64 with NVIDIA | INT4 | 7.5 GiB graphics memory, 15 GiB RAM | 8.6 GB |
| | INT8 | 9.5 GiB graphics memory, 15 GiB RAM | 9.3 GB |
| | BF16 | 22.5 GiB graphics memory, 23 GiB RAM | 10.6 GB |
| Mac with Apple silicon | MLX 4-bit | 24 GiB RAM | 10.9 GB |
| | MLX 8-bit | 32 GiB RAM | 11.8 GB |

The app recommends the smallest variant that fits. The runtime is an extra one-time download, about 3.9 GB on Linux. For Windows, the publisher does not state the full size.

- **Mac:** Flash is not available in the Mac package yet. So far it only runs in a version you build yourself.
- **Windows and Linux:** Flash has not been tested on real NVIDIA cards yet.
- **Not supported:** Intel Macs and graphics cards by AMD and Intel.

## Install

1. Open **Settings → Models → Music generation** and click **Add model**.
2. Choose **ACE Music v1 Flash** and a variant.
3. Click **Review license and install**.
4. Read the license, tick the box and click **Agree and install**.

You can cancel the download and continue later. After that, new songs need no internet connection.

## The license in brief

Only the full text is binding. The app shows it before you agree.

- **Publish and sell:** You may do both with your music under the terms of the license. ACE Music claims no rights in it, but does not promise that it is unique or free of third-party rights.
- **Your inputs:** You need the rights to lyrics, scores and other material. Do not imitate identifiable artists without their prior consent.
- **Revenue above USD 500,000 in twelve months:** You must notify ACE Music and then need a separate license (Section 4.2). Affiliates count too, and so may business customers.
- **AI training:** The results must not train or improve other AI models. The license text lists a few exceptions.

The app stores your agreement only on this computer.

## Manage and remove

Open **Settings → Models → Engines** and click **Manage** next to ACE Music v1 Flash:

- **Verify** and **Repair** help when files are missing or damaged.
- **Remove runtime** deletes the runtime. This only works once no Flash songs are left in the queue.
- **Delete intermediate results** frees space. Existing Flash songs can then no longer be regenerated from a position.
- **Reset agreement** locks Flash until you accept the license again.

Delete the model files under **Music generation**. Your finished songs always stay.

## Limits

Flash does not work through [phone access](../phone/) or [MCP](../mcp/), other engines do. [LoRAs](../loras/) for ACE-Step do not fit Flash.

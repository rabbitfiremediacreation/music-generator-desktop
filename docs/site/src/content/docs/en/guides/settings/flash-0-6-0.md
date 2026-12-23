---
draft: true
title: Use less memory with ACE Music v1 Flash
description: Set DiT precision and Low VRAM of the native MLX engine.
sidebar:
  order: 7
  badge: "0.6.0"
---

<!-- For 0.6.0: belongs into flash.md as a section, before “Use your own LoRA”. -->

Under **Settings → Models → Engines**, unfold **ACE Music v1 Flash · Native MLX** below the table. The section appears once the experimental engine is installed.

- **DiT precision:** `BF16` is the default. `8-bit` and `4-bit` need less memory for the part that turns the written music into sound. **Even with the same seed, a different song can result.**
- **Low VRAM:** keeps only the parts of the model in memory that are computing. Preview, pause and resume still work. In return, every song loads the models again and takes longer, also after a pause. A change applies from the next song.

A new precision applies to new songs. A new ending, an extended song and another quality keep the one of the original. **ⓘ Recording details** show what was used. MCP and phone access follow the desktop settings.

The language model, drafter and text encoders use 4-bit or 8-bit, depending on the variant you choose as the model.

On an M5 Pro, test songs of about 60 s needed up to 11.1 GB with the 8-bit variant. With `8-bit` it was 9.8 GB, with `4-bit` 9.1 GB and with Low VRAM 6.4 to 7.1 GB. Low VRAM did not change the result. Other Macs and longer songs have not been measured, so the minimum memory of the app stays the same.

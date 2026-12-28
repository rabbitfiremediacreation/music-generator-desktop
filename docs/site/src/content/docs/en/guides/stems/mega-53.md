---
title: Separate up to 53 stems
description: Separate, group and merge individual instruments with MVSep Mega 53.
sidebar:
  order: 5
---

From version 0.4.0, **MVSep Mega 53** separates recordings into up to 53 stems, from kick and snare to saxophone and lead vocals. You will find the model under **Settings → Models → Separation models → Add model** (about 1.4 GB). It needs the **Stem separation runtime** with PyTorch, also [on the Mac](../separate/#when-the-mac-needs-pytorch).

## Choose stems

Under **Separation goal**, select only what you need. This saves time and storage.

- **All without aggregate stems** takes all individual instruments.
- **Only aggregate stems** takes combined stems such as drums or strings.

If you select both, overlapping aggregate stems start muted in the mixer. Otherwise you would hear instruments twice.

## Keep an overview

- The mixer collects many stems in **groups** such as drums, bass and vocals. Click a group to open it. Each group has its own controls.
- **Clean up stems** preselects very quiet stems and combines them as **Leftovers**. Listen first with **S**.
- **Merge tracks** turns a selection into one new track. Effects and faders are not included.

Save the mix afterwards, or the new track is lost.

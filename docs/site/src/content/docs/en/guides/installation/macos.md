---
title: macOS
description: Install Music Generator Desktop on a Mac with an Apple chip or Intel processor.
sidebar:
  order: 2
---

**Apple menu → About This Mac** tells you which package you need. With an Apple chip (M1 or newer), choose `macos-arm64`. With an Intel processor, choose `macos-x64`.

## Install

1. Open the downloaded DMG file.
2. Drag **Music Generator** onto **Applications**.
3. Eject the disk image.
4. Start the app from the **Applications** folder.

Don't start the app from the disk image. It detects this and asks you to copy it first.

The ZIP package works too: unpack it and move the app to **Applications** or another folder you can write to.

The [first setup](../first-setup/) opens on the first launch.

## Folders on other drives

macOS only lets the app use folders you have selected yourself. Always set custom song and model folders with **Browse…**. Typing a path is not enough.

## Intel Macs

Support for Intel Macs is experimental. Everything runs on the CPU, and a song can take many minutes. Start with the **Standard** model, the **0.6B** language model and ten seconds of music.

Some features are not available on Intel Macs, including stem separation.

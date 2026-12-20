---
title: Linux
description: Run Music Generator Desktop as an AppImage on Linux with Vulkan, CPU or NVIDIA CUDA.
sidebar:
  order: 4
---

Music Generator comes as an AppImage, a single file that needs no installation. There are two editions:

- `linux-x64.AppImage` uses Vulkan or the CPU and suits most computers.
- `linux-x64-cuda.AppImage` is for NVIDIA cards with driver **570.124.06** or newer. This edition has not been accepted on real NVIDIA hardware yet.

## Start the app

Make the file executable and open it:

```sh
chmod +x Music-Generator-0.5.0-linux-x64.AppImage
./Music-Generator-0.5.0-linux-x64.AppImage
```

Change the file name for the CUDA edition. The [first setup](../first-setup/) opens on the first launch.

## If FUSE is missing

If your system reports that FUSE is not available, extract the AppImage and start it from the resulting folder:

```sh
./Music-Generator-0.5.0-linux-x64.AppImage --appimage-extract
./squashfs-root/AppRun
```

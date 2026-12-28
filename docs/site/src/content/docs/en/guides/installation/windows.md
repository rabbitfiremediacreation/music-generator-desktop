---
title: Windows
description: Set up Music Generator Desktop on Windows 10 or 11 with the installer or as a portable app.
sidebar:
  order: 3
---

You have two options. The **MSI installer** sets up the app with a Start menu entry. The **ZIP** runs from a folder without installation.

## Using the installer

1. Open `Music-Generator-0.5.2-windows-x64.msi`.
2. Follow the wizard and confirm the request for administrator rights.
3. Start **Music Generator** from the Start menu.

## As a portable app

1. Extract the **entire ZIP** to a local drive, not a network drive.
2. Keep the EXE together with the `engine` and `WebView2` folders.
3. Open **Music Generator** in that folder.

## If SmartScreen shows a warning

Windows may show a warning on the first launch. First check that the file comes from the [official release page](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.5.2). Then choose **More info → Run anyway**.

The [first setup](../first-setup/) opens on the first launch.

## Graphics card

With a current graphics driver, the app uses your graphics card through Vulkan. Supported NVIDIA cards can also use CUDA. If the app finds an NVIDIA card but no driver, it tells you so during setup. If the CUDA runtime is missing, from version 0.5.1 **Easy** downloads it together with an ACE-Step model (about 384 MiB, directly from NVIDIA). You can skip this step. If your model is already installed, **Easy** offers the download afterwards. The active backend appears at the top right next to **Compute**.

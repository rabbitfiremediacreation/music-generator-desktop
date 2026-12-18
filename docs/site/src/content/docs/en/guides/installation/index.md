---
title: Installation
description: Find the right Music Generator Desktop package for Mac, Windows or Linux.
sidebar:
  label: Choose a package
  order: 1
---

Download the package for your computer from the [0.4.0 release page](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.4.0). You will find it under **Assets**.

| Computer | Package | Requirements |
| --- | --- | --- |
| Mac with Apple chip (M1 or newer) | `macos-arm64.dmg` or `.zip` | macOS 14 or newer |
| Intel Mac (experimental) | `macos-x64.dmg` or `.zip` | macOS 13.3 or newer, at least 8 GiB RAM |
| Windows PC | `windows-x64.msi` or `.zip` | Windows 10 or 11 (x64), current graphics driver |
| Linux PC | `linux-x64.AppImage` | x64, Ubuntu 22.04 or a compatible newer distribution, current graphics driver |
| Linux PC with NVIDIA card | `linux-x64-cuda.AppImage` | as above, plus NVIDIA driver 570.124.06 or newer |

All file names start with `Music-Generator-0.4.0-`.

## Continue with your system

- [Install on a Mac](./macos/)
- [Install on Windows](./windows/)
- [Install on Linux](./linux/)

## What else you need

- **Internet access** for the first setup. After that you create music offline.
- **Several GB of free space** for the models. The setup wizard shows the exact size before it downloads anything.
- **Python 3.12** on Windows and Linux only, and only for [separating stems](../stems/separate/).

## Verify your download

Each package comes with a file ending in `.sha256`. If the checksum of your download matches it, the file is complete and unchanged.

| System | Command |
| --- | --- |
| macOS | `shasum -a 256 FILE` |
| Windows (PowerShell) | `Get-FileHash FILE` |
| Linux | `sha256sum FILE` |

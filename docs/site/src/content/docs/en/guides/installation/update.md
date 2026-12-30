---
title: Update and back up
description: Update Music Generator Desktop and back up songs, models and settings.
sidebar:
  order: 6
---

Songs, models and settings are stored outside the app. They survive an update.

## Back up your data

1. Close Music Generator.
2. Copy the data folder to a safe place.
3. If you chose your own song folder, copy that too. From version 0.5.1, the same goes for the folder for tracks and Flash intermediate results.

| System | Data folder |
| --- | --- |
| macOS | `~/Library/Containers/de.alphatester.music-generator/Data/Library/Application Support/de.alphatester.music-generator/` |
| Windows | `%LOCALAPPDATA%\de.alphatester.music-generator\` |
| Linux | `~/.local/share/de.alphatester.music-generator/` |

The data folder contains `music.db` with your library and settings. **Settings → Library & export** shows where songs and models are stored. You don't need to back up models because you can download them again.

The data folder also holds access keys, for example for MCP. Don't pass a backup on to others.

## Update the app

:::caution[Updating from 0.5.2 or older]
On first launch, 0.6.0 converts your library and makes a backup in the `backups` folder beforehand. 0.5.2 and older versions can no longer open the converted library afterwards. This also applies to 0.4.1 on an Intel Mac that shares the library.
:::

Click **Settings → About the app → Check for updates**. What happens next depends on your system:

- **macOS:** The stable version downloads updates in the background and installs them when you quit. For this, the app must be in the **Applications** folder.
- **Windows with installer:** Download the new MSI and open it. It replaces the old version.
- **Windows portable:** Extract the new ZIP to a new folder and delete the old one.
- **Linux:** Download the new AppImage, make it executable and delete the old one.

## Preview versions

Under **Update stream** you choose which versions to follow:

- **Stable:** published, stable versions
- **Daily:** one automatic build per day
- **Develop:** builds after changes to the source code

Preview versions can contain bugs. Back up your data first: an older app may not be able to open a newer library.

## Change storage folders

You will find everything under **Settings → Library & export**:

- **Change song storage** moves your songs to a new folder.
- **Move models…** takes your downloaded models along.
- From version 0.5.1, **Tracks and Flash intermediate results → Move…** takes along separated tracks and what Flash keeps to continue songs. New files then go there too. **Back to the data folder** undoes this.

If a folder is on an external drive, connect the drive before you start the app. `music.db` and the engines always stay in the data folder.

![Settings for song folder, model folder and the default download format.](../../../../../assets/screenshots/manual/en/settings-library.webp)

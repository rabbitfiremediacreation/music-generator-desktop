---
title: Uninstall
description: Remove Music Generator Desktop from Mac, Windows or Linux, with or without your songs and models.
sidebar:
  order: 7
---

Removing the app does not delete your songs, models and settings. If you install it again later, everything is still there. To remove the data as well, delete it in a second step.

## Before you start

1. **Save your songs:** [Export](../../library/export/) what you want to keep or [back up the data folder](../update/#back-up-your-data).
2. **Note your folders:** Check **Settings → Library & export** to see where songs and models are stored. You have to delete your own folders by hand later.
3. **Quit the app:** Let running jobs finish or cancel them, then close the app.

:::caution[Deleting is permanent]
The steps under “Delete the data” also remove your library. Without a backup, you cannot restore it.
:::

## Mac

### Remove the app

Open **Applications** in Finder and drag **Music Generator** to the Trash.

### Delete the data

1. In Finder, choose **Go → Go to Folder…** (<kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>G</kbd>).
2. Enter `~/Library/Containers/`.
3. Move the folder `de.alphatester.music-generator` to the Trash. Finder may show it as **Music Generator**.
4. Delete your own song and model folders if you chose any.

This folder holds the library, settings, engines, logs and all songs and models without a custom location. An empty folder with the same name can remain under `~/Library/Application Scripts/`. You can delete it too.

## Windows

### Remove the app

- **With installer:** Open **Settings → Apps → Installed apps** (**Apps & features** on Windows 10), find **Music Generator** and choose **Uninstall**.
- **Portable:** Delete the extracted folder.

### Delete the data

1. Press <kbd>Windows</kbd> + <kbd>R</kbd>, enter `%LOCALAPPDATA%` and delete the folder `de.alphatester.music-generator` there. It contains the library, settings, engines and logs.
2. Open `%APPDATA%` the same way and delete the folder `de.alphatester.music-generator` there too. It only stores the window position.
3. If you set up ACE Music v1 Flash with a preview build, also delete the folder `mg-flash` in `%LOCALAPPDATA%`.
4. Delete your own song and model folders if you chose any.

If you installed Python 3.12 only for separating stems, you can remove it under **Apps** as well.

## Linux

### Remove the app

Delete the AppImage. If you extracted it, delete the `squashfs-root` folder too. You only need to remove an application menu entry if you created one yourself.

### Delete the data

```sh
rm -r ~/.local/share/de.alphatester.music-generator
rm -r ~/.config/de.alphatester.music-generator
```

The first folder contains the library, settings, engines and logs. The second only stores the window position. If you set `XDG_DATA_HOME` or `XDG_CONFIG_HOME`, the folders are there instead. Then delete your own song and model folders if you chose any.

## Clean up other devices

- **Phone:** Remove the app or the web app from the home screen. Delete the certificate as well. On iPhone it is under **Settings → General → VPN & Device Management**, on Android in the security settings.
- **MCP:** Remove the `music-generator` entry from your AI assistant's configuration. If you imported a certificate for network access, delete it there too.
- **Hugging Face:** If you created a token only for Music Generator, revoke it in your Hugging Face account.

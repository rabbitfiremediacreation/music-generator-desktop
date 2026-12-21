---
title: Phone access
description: Control your library and song creation from your phone on your home network.
sidebar:
  order: 4
---

Listen to songs, download them and start new ones from the sofa: phone access lets you control your studio on your own Wi-Fi. Your computer still creates the music. It has to stay on with the app running.

## Turn it on

Open **Settings → Phone access** and set the switch to **On**. Computer and phone must be on the same network.

![Phone access with QR codes for the iPhone app and web app. Address and key are examples.](../../../../../assets/screenshots/manual/en/settings-phone.webp)

## Set up the web app

To encrypt the connection, you trust your computer's certificate once.

1. Scan the **Web app / PWA** code with your phone's camera.
2. Download the certificate. **Compare the fingerprint** with the one in the settings on your computer before you trust it.
3. Install it:
   - **iPhone:** Install the profile under **Settings → General → VPN & Device Management**. Then turn on full trust under **General → About → Certificate Trust Settings**.
   - **Android:** Search the settings for **Install a certificate** and choose a CA certificate. The menu name depends on the manufacturer.
4. Return to the setup page in the browser and tap **Open HTTPS web app**.
5. Tap **Scan QR code** and scan the code under **iPhone app** on your computer. You can also type the access key.

Use the share menu in Safari or your browser's install function to add the web app to the home screen.

## Connect the iPhone app

For the **Music Generator Remote** app, set up the certificate first as well (steps 1 to 3). Then scan the code under **iPhone app** with the camera.

You can also start songs with [ACE Music v1 Flash](../../music/flash/#start-songs-from-your-phone-or-with-mcp) from your phone. Accept its license in the desktop app first.

## Stay safe

- Only use phone access on networks you trust. Anyone with the key can control your library.
- **New key** locks out all previous devices. Connect yours again afterwards.
- When set to **Off**, access is closed. Your jobs continue on the computer.

If the connection fails, see [troubleshooting](../../help/troubleshooting/#the-phone-cannot-find-the-computer).

---
title: AI assistants with MCP
description: Connect an MCP client to Music Generator Desktop and control the studio in conversation.
sidebar:
  order: 5
---

MCP lets an AI assistant control your running studio. You might say: *Create three calm piano pieces of 60 seconds each and export them as MP3.* Everything the assistant does is visible in the app too.

## Set it up

1. Open **Settings → MCP & integrations** and turn on **Enable MCP**.
2. Leave **Access** on **Only this computer** if the assistant runs on the same machine.
3. Click **Apply MCP**. The service now shows **Active**.
4. Click **Copy client configuration** and paste it into your assistant's MCP settings.

![MCP service with local access, port and server address.](../../../../../assets/screenshots/manual/en/settings-mcp.webp)

The app has to stay open. Keep the fixed port so you only have to enter the configuration once.

:::caution
The copied configuration contains your access key. Don't share it and don't upload it to a public repository.
:::

## What the assistant can do

- create songs, variants and remixes and follow the queue, also with [ACE Music v1 Flash](../../music/flash/#start-songs-from-your-phone-or-with-mcp)
- render Flash songs again at a higher quality
- [master](../../library/mastering/#master-with-mcp) songs and switch between original and master, also with proposals per track and own curves
- search the library, rename songs and sort them into folders
- analyze audio files
- separate, mix and repair stems
- export songs and stems
- choose models and change settings

Deleting a finished song or removing a master requires a confirmation.

If you work with a coding agent, the **Debug tools for MCP** under **Labs** also let it read logs and draft a bug report, see [Report a problem](../../help/report-problem/).

## From another computer

**Local network** makes the studio available to other computers. The connection is encrypted, so the client has to trust the app's certificate. The [technical MCP guide](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.5.2/docs/mcp.md) (in German) explains how and lists all tools.

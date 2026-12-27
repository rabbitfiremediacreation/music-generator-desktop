---
title: Report a problem
description: Report a bug on GitHub with a ready-made template, by hand or with a coding agent.
sidebar:
  order: 3
---

Under **Settings → Report a problem**, the app gathers everything a good bug report needs. It sends nothing. You decide what you publish.

First check [Troubleshooting](../troubleshooting/) to see whether there is already a solution.

## Create the template

1. Click **View existing issues** and check whether the problem has already been reported.
2. Describe the error under **What happened?** and, below it, how it can be reproduced.
3. Read the preview and click **Copy template**.
4. Click **Open new issue**, paste the template in the browser, enter a title and submit the issue. You need a GitHub account.

## What the template contains

Besides your description, it contains the app version, computer, saved settings, installed engines and the five latest errors. The app does not include prompts, lyrics or titles. It hides folder paths, user names in paths and common access keys.

An error message can still contain a file name. Issues on GitHub are public, so always read the template first.

## Save the logs

If the template is not enough, click **Save logs** and choose a place on your computer. The ZIP file contains the logs of the app and its engines and the details about app and computer. The app does not send it.

:::caution
Look through the file before you share it. The logs may contain prompts, lyrics, titles and file names. The app hides folder paths and common access keys.
:::

## With a coding agent

An agent connected [through MCP](../../settings/mcp/) can investigate the error itself and draft an issue. To allow this, turn on the **Debug tools for MCP** under **Settings → Labs** and save.

:::caution
The agent can then read the logs of the app. These may contain lyrics, titles and file names. Turn the switch off again when you no longer need it.
:::

The app publishes nothing here either and instructs the agent to show you the text first. It cannot check whether the agent complies. If the agent has its own access to GitHub, only let it publish after asking you.

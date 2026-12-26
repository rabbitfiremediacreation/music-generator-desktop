---
draft: true
title: Record songs again with the other model
description: Record the score of an ACE Music v1 Flash song again with YuE2, and the other way round.
sidebar:
  order: 8
  badge: "0.6.0"
---

<!-- For 0.6.0: belongs in flash.md as a section, after the one about working with the score. -->

**ACE Music v1 Flash** and **YuE2** can read the same score. This Labs feature records a finished song again with the other model. Turn it on under **Settings → Labs → Record songs again with the other model**. It is experimental.

1. Open the details of a finished song and click **Record again with YuE2 3B** or **Record again with ACE Music v1 Flash**.
2. Click **Prepare in the form**. The app selects the other model and fills in the score, lyrics, style and length.
3. Change what you like and start the recording yourself.

**This makes a new recording, not a conversion.** Voice, sound and accompaniment are new, and the original stays unchanged. A recording by Flash can be longer than the song by YuE2: YuE2 stops at the length you set, while Flash plays the whole score. The details of the new song name its original, and the song also shows the model, license and terms behind the score.

## When it does not work

- **No score:** The button is missing for songs without a stored score. For YuE2, only instrumentals and songs with your own score have one so far.
- **Too long or too large:** YuE2 accepts up to 6 minutes and 16 KiB of score, Flash up to 10 minutes and 32 KiB. The app tells you beforehand and shortens nothing.
- **Missing model:** A button takes you to the setup. If the model does not run on your computer, the app says so.

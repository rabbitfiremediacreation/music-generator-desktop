---
title: 0.4.0
description: What is new in Music Generator 0.4.0.
draft: true
sidebar:
  order: 1
---

## Labs: new lyrics on an existing melody

**Experimental.** The results do not yet match what we have in mind. Often either the lyrics or the melody fit, rarely both.

- The new **Labs** section in Settings contains features to try out. **Sing new lyrics to an existing melody** is off by default.
- Once enabled, **Generate AI track** in the mixer also offers **Vocals with new lyrics (Labs)**. Choose the vocal track that provides the melody, enter the new lyrics and set the vocal language.
- The new vocals are added to the mix as a separate track, and the previous vocal track is muted. **Undo** reverts both.
- The feature requires ACE-Step 1.5 SFT or XL SFT.

[#392](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/392) · [Measurements and limitations (German)](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/main/docs/issue-253/README.md)

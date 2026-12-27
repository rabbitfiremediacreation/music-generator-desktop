---
title: Chord sheet to play along
description: Turn a song into a sheet with lyrics and chords, correct it, print it and save it as a PDF.
sidebar:
  order: 10
---

The app turns a finished song made with **ACE Music v1 Flash** or **YuE2 3B** into a sheet with lyrics and chords. The feature is experimental and off by default.

1. Under **Settings → Labs**, turn on **Chord sheet with lyrics** and click **Save**.
2. Click the title of the song, then **Chord sheet**.
3. Read through the sheet and correct it right in the text.
4. Choose **Print** or **Save as PDF**.

If the button is missing, the song has no saved score, the app cannot read it, or it contains no chords. Sung YuE2 songs from versions before 0.6.0 only have a score if you pasted it yourself. The app does not recognize chords from an audio file.

## How to read the sheet

```text
[Intro]
| C | Am F | G | G |

[Verse]
C      Am      F       G
Evening settles on the rooftops
```

- **Chords above the lyrics** are placed approximately. The score says in which bar a chord starts, but not on which syllable. Move them with spaces.
- **Chords between bars** stand for whole bars. The app shows sections without lyrics this way, such as intros and instrumentals.
- **N.C.** means that no chord sounds here.

If the sections in the lyrics do not match the score, the chords appear bar by bar above the sections, not above the single lines. It works best when your lyrics name sections such as `[Verse]` and `[Chorus]`.

The chords come from the planned score. The recording can differ from it.

## Keep your corrections

The app does not remember your corrections. Save the sheet as a PDF before you close it. If there are unsaved changes, the app asks before it closes. When you open the sheet again later, it is made anew from the score.

The app cannot open the PDF again, so finish your corrections before you save. The footer of every page names the app and the model the chords come from.

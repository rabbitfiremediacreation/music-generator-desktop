---
title: Extend a song
description: Continue a song with ACE-Step and choose the transition.
sidebar:
  order: 6
---

From version 0.4.0, ACE-Step can add a continuation to a song, up to a total of ten minutes. The original is kept. The feature is experimental: voice and beat may change in the new part.

1. Open **••• → Extend song** in the library.
2. Set how much to add under **Extra seconds**.
3. Choose the **Transition**.
4. Adjust description and style and start the job.

## The right transition

- **Automatically trim quiet ending** looks for silence at the end and blends there. Start with this one.
- **Choose cut point** sets the position by hand. **Listen up to cut point** plays the five seconds before it.
- **Keep entire original** places the continuation after the whole recording.

The extension always counts from the original length: one minute plus 30 extra seconds makes 1:30.

Stereo WAVs with 48 kHz and 16 or 24 bits are supported. The extended version is 16-bit. Songs from ACE-Step and from [ACE Music v1 Flash](../flash/#extend-with-ace-step) fit. For Flash songs, the menu item is called **Extend recording with ACE-Step**.

If the new part stays silent, the app tells you. On Windows and Linux, it also names a switch that helps on older cards: [The extension stays silent](../../help/troubleshooting/#the-extension-stays-silent).

If the recording was made with another model, the extended version also lists that model’s terms under **••• → Usage terms**, in the **Source recording** section.

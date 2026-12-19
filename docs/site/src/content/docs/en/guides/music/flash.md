---
title: Songs with ACE Music v1 Flash
description: Listen to songs while they are being made, edit the score, rearrange sections and raise the quality later.
draft: true
sidebar:
  order: 8
  badge: "0.5.0"
---

**ACE Music v1 Flash** by [ACE Music](https://acemusic.ai) first writes a score for your idea and then records the song. This lets you reuse the melody and structure later. You have to [set up the engine](../../settings/flash/) first.

## Create a song

1. In the studio, pick the model **ACE Music v1 Flash** under **Choose models**.
2. Describe the song. Vocals need lyrics, otherwise switch to instrumental.
3. Set the **Length**, from 5 seconds to 10 minutes. **Let the model choose the length** turns your value into the upper limit.
4. Choose the **Quality**: **Fast**, **Standard**, **High** or **Very high**.
5. Click **Generate**.

With the same settings and seed, melody, lyrics and structure stay the same at every level. Higher levels work out the sound more precisely and take longer. So you can collect ideas with **Fast** and render the best one in higher quality later.

Under **Advanced**, you set tempo, key, meter and vocal language. These are hints, the model may deviate from them.

## Listen while it is being made

While the song is being made, its row shows:

- **Listen now** plays what is already finished. The player then takes over at the same position.
- **Pause generation** stops for a while. **Resume generation** continues, even after you restart the app.
- **Stop and keep as draft** saves the finished part.

**Cancel** discards the song.

## Raise the quality later

Click **HQ** in the song row and choose a level. Here you also get **Ultra** with 100 iterations. It takes much longer, but beyond **Very high** the sound changes only a little.

This does not create a new song but another version of it. Switch between the versions in the details. The one you select is used for playback, export and further editing. Drafts and songs with a new ending cannot be rendered again.

## Jump to song sections

Below the waveform, the player shows the intro, verse, chorus and other sections. A click jumps there, **Repeat section** plays the section in a loop. The positions are calculated from the score and usually accurate to half a second.

## Turn a song into new versions

All of these leave the original unchanged. With the first three, the app fills in the form and you start the song yourself. The model then records the whole song anew, including the accompaniment.

| You want to | How to do it |
| --- | --- |
| change the style, instruments or voice | **••• → Remix from the score** |
| have other lyrics sung | **••• → New lyrics, same melody** |
| repeat the chorus, move or remove sections | **Rearrange song sections** in the details, then **Fill the form** |
| redo only the ending | **Regenerate from a position** in the details, then **Generate new ending** |

When you rearrange sections, the lyrics follow the new order if their sections clearly match the score. Otherwise they stay as they are and the app tells you. With a new ending, everything before the chosen position stays.

**Remix** in the same menu is a different way: It uses the recording as its source and needs [ACE-Step](../remix/).

## Work with the score

**Show score** in the details opens the notes in ABC format. You can copy them or bring them into the form with **Use score for a new song**.

**Export as MIDI** saves vocals, instrument melody and chords on separate tracks for your DAW. The file contains the planned score and is not a transcription of the recording. The two can differ.

Paste a score of your own under **Advanced → Score** or load it with **Import ABC file**. You can also transpose it there by up to twelve semitones. Only use compositions you have the rights to.

## Experimental engine for Apple silicon

**ACE Music v1 Flash · Native MLX** is our own implementation without Python. ACE Music neither made nor reviewed it. It uses the same model files and offers the same functions. Each of the two engines can only regenerate its own songs from a position.

On an M5 Pro with 64 GB, a 74-second song (4-bit, 16 iterations) took 37 instead of 45 seconds with the model already loaded. In return it needed 2 to 3 GB more memory.

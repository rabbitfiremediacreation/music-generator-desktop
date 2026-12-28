---
title: Songs with ACE Music v1 Flash
description: Listen to songs while they are being made, rework and extend them, and raise the quality later.
sidebar:
  order: 8
---

**ACE Music v1 Flash** by [ACE Music](https://acemusic.ai) first writes a score for your idea and then records the song. This lets you reuse the melody and structure later. You have to [set up the engine](../../settings/flash/) first.

## Create a song

1. In the studio, pick the model **ACE Music v1 Flash** under **Choose models**.
2. Describe the song. Vocals need lyrics, otherwise switch to instrumental.
3. Set the **Length**, from 5 seconds to 10 minutes. **Let the model choose the length** turns your value into the upper limit.
4. Choose the **Quality**: **Fast**, **Standard**, **High** or **Very high**.
5. Leave **Creativity** at 0 or move the slider: left makes the result more predictable, right more varied.
6. Click **Generate**.

With the same settings and seed, melody, lyrics and structure stay the same at every level. Higher levels work out the sound more precisely and take longer. So you can collect ideas with **Fast** and render the best one in higher quality later.

Under **Advanced**, you set tempo, key, meter and vocal language. These are hints, the model may deviate from them.

## Listen while it is being made

While the song is being made, its row shows:

- **Listen now** plays what is already finished. The player then takes over at the same position.
- **Pause generation** stops for a while. **Resume generation** continues, even after you restart the app.
- **Stop and keep as draft** saves the finished part.

**Cancel** discards the song.

## Raise the quality later

Click **HQ** in the song row and choose a level. Here you also get **Ultra** with 100 iterations. It takes much longer, but beyond **Very high** the sound changes only a little. You can keep playing the song while the app is rendering.

HQ always renders the sound in one pass instead of in sections. That means there are no transitions, and details of the sound and the stereo width can change too. Very long songs need more memory this way: about 2.5 GiB extra for 10 minutes in a test on a Mac. If there is not enough memory, you see a message and your song stays as it is.

If the engine of the song is out of date, the **HQ** menu says so. **Engines** then takes you straight to the update. With the official engine, you can still raise the quality. From version 0.6.0, **Native MLX** needs the current engine package for it.

The app checks that raising the quality results in the same music. If it differs, your song stays as it is. For songs from 0.5.2 or older, the app needs the intermediate results for this. If you deleted them, the quality of such a song can no longer be raised.

With the official engine, the percentage stands still while the sound is being rendered, even though everything is fine. The running clock shows that the app is still working. After **Cancel**, it can take a little over 10 seconds until the engine is free.

This does not create a new song but another recording of the same music. Use the **Quality** slider in the song details to switch between the finished levels. The one you select is used for playback, export and further editing. Drafts, extended songs and songs with a new ending cannot be rendered again.

## Jump to song sections

Below the waveform, the player shows the intro, verse, chorus and other sections. A click jumps there, **Repeat section** plays the section in a loop. The positions are calculated from the score and usually accurate to half a second.

## Turn a song into new versions

Click **New version** in the song details and choose what you want to change. **••• → New version…** in the song menu does the same. The original always stays unchanged.

| You want to | Choose |
| --- | --- |
| change the style, instruments or voice | **Different style** |
| have other lyrics sung | **New lyrics** |
| repeat the chorus, move or remove sections | **Rearrange sections** |
| redo only the ending | **New ending** |
| make the song longer | **Extend** |

![Expanded song with the five ways to make a new version and the LoRA it used.](../../../../../assets/screenshots/0.5.0/flash-versions-en.webp)

*0.5.0 development build with sample data.*

**The first three** fill in the form, and you start the song yourself. The model then records the whole song anew, including the accompaniment. When you rearrange sections, the lyrics follow the new order if their sections clearly match the score. Otherwise they stay as they are and the app tells you.

**New ending** keeps everything before the point you choose. Pick a section, the playback position or a second and click **Generate new ending**. The choice only appears while the intermediate results of the song are still there. If no new version is possible at all, the app tells you why.

**Remix from recording** in the song menu is a different way: It uses the recording as its source and needs [ACE-Step](../remix/).

## Extend a song

**Extend** only appears for finished songs of the experimental engine **Native MLX**, see [Two engines for the Mac](../../settings/flash/#two-engines-for-the-mac).

1. Enter the new total length: at least 10 seconds more than now, at most 600 seconds.
2. For songs with vocals, add new lyrics at the end if you like.
3. Click **Extend song**.

The app starts about 10 seconds before the end, or in the middle of songs shorter than 20 seconds. From there, the old recording fades into the new music, so the ending is new too. The new song can turn out a few seconds shorter than requested, and results vary. If you do not like one, click **Try again with a new seed** on the extended song. This works while the original and its intermediate results are still there.

If **Extend** is missing, the song was made by the official engine, is a draft or already almost ten minutes long, or its intermediate results were deleted.

### Extend with ACE-Step

You can continue songs of the official engine too, using ACE-Step: Choose **••• → Extend recording with ACE-Step** in the song menu. [Extend a song](../extend/) explains the next steps.

Flash saves in 24-bit, the extended version is 16-bit. The original stays unchanged. Under **••• → Usage terms**, the extended version also lists the terms of ACE Music v1 Flash in the **Source recording** section.

## Work with the score

**Score** in the song details opens the notes in ABC format. A click in the text copies them. With **Different style**, the score is in the form as well, and you can edit it there.

For your DAW, open the download menu in the song row and choose **MIDI · Score**. Vocals, instrument melody and chords are on separate tracks. Each track comes with a General MIDI sound: voice, piano and strings. You can change it in your DAW. The file contains the planned notes and is not a transcription of the recording. The two can differ.

Paste a score of your own under **Advanced → Score** or load it with **Import ABC file**. Once there are notes in it, two sliders appear side by side:

- **Transpose** moves the entire piece by up to twelve semitones.
- **Vocal octave** moves only the sung melody by up to two octaves. The accompaniment stays where it is.

Only use compositions you have the rights to.

![The Score section with ABC notes, opened help and the sliders Transpose and Vocal octave.](../../../../../assets/screenshots/0.5.0/flash-score-en.webp)

*0.5.0 development build with sample data.*

## Record again with the other model (Labs)

**ACE Music v1 Flash** and **YuE2** can read the same score. This Labs feature records a finished song again with the other model. Turn it on under **Settings → Labs → Record songs again with the other model**. It is experimental.

1. Open the details of a finished song and click **Record again with YuE2 3B** or **Record again with ACE Music v1 Flash**.
2. Click **Prepare in the form**. The app selects the other model and fills in the score, lyrics, style and length.
3. Change what you like and start the recording yourself.

**This makes a new recording, not a conversion.** Voice, sound and accompaniment are new, and the original stays unchanged. A recording by Flash can be longer than the song by YuE2: YuE2 stops at the length you set, while Flash plays the whole score. The details of the new song name its original, and the song also shows the model, license and terms behind the score.

### When it does not work

- **No score:** The button is missing for songs without a stored score. Sung YuE2 songs from versions before 0.6.0 only have a score if you pasted it yourself.
- **Too long or too large:** YuE2 accepts up to 6 minutes and 16 KiB of score, Flash up to 10 minutes and 32 KiB. The app tells you beforehand and shortens nothing.
- **Missing model:** A button takes you to the setup. If the model does not run on your computer, the app says so.

## Fine-tune the result

The less common settings are under **Advanced**. If you leave them alone, the model's own defaults apply. **ⓘ** next to a section shows explanations.

| Setting | What it does |
| --- | --- |
| **Creativity by stage** | Sets song plan, score and music one by one. If you then move **Creativity** at the top of the form, the slider replaces all three temperatures. |
| **Song plan → Custom description** | Replaces the description the model writes for itself before the music. Up to 2,048 characters. With **Use only this description**, score and music ignore the prompt at the top of the form. |
| **Rendering → Method** | Decides how the finished music is turned into sound. Melody and lyrics stay the same. **Midpoint** is the default, **AB3** is about as accurate, **Euler** is less accurate. |
| **Rendering → Section overlap** | How much is computed twice for a smooth transition. Only matters for songs longer than about 30 seconds. |
| **Rendering → Render in one pass** | Computes the sound in one go. There is no live preview then, and long songs need more memory. Applies to new songs, **HQ** always works this way. |
| **Guidance (CFG)** | Mac only. On NVIDIA cards, Flash computes without CFG, so the control is missing there. |

Add **your own LoRA** under **Advanced → LoRA → Manage** and select it next to that button. More under [Use your own LoRA](../../settings/flash/#use-your-own-lora).

![The Flash form: Creativity directly below Quality, and under Advanced the LoRA selection with Manage and its strength.](../../../../../assets/screenshots/0.5.0/flash-form-en.webp)

*0.5.0 development build with sample data.*

A new ending, an extension and another quality continue with the other settings of the original. A LoRA has to be still there for that.

## Start songs from your phone or with MCP

Your phone and an AI assistant control your running app, and your computer still does all the work. Accept the license in the desktop app first. You cannot do that through the phone or MCP.

- **[Phone access](../../settings/phone/):** You enter the idea, style, lyrics or instrumental, length, versions and seed. The model decides everything else.
- **[MCP](../../settings/mcp/):** An AI assistant can set the same Flash options as the song form, such as tempo, key, vocal language or your own score. They belong in the `flash` field, [see the examples in the technical guide](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.5.2/docs/mcp.md#ace-music-v1-flash) (in German). It can also extend songs of the engine **Native MLX**.

With MCP, the assistant can also [raise the quality of a finished song](#raise-the-quality-later) and then [master it](../../library/mastering/#master-with-mcp). [See how it works](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.5.2/docs/mcp.md#song-hochrechnen-und-mastern) (in German). Neither is possible from the phone.

You can only choose a LoRA for new songs in the desktop app.

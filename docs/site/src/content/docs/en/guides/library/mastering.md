---
title: Master songs
description: Adjust tone, stereo width and loudness of finished songs and compare them with the original.
sidebar:
  order: 4
---

Mastering gives a finished song its final polish: the app measures it and adjusts tone, stereo width and loudness. This works with every song that exists as audio, no matter which engine made it. None of it happens on its own, and the original is always kept.

## Master a song

1. Click **Master** in the song row or in the song details.
2. Choose a **Preset**.
3. Check the **Style** and its **Style strength**. **Automatic** and 50 % usually fit.
4. Choose what it is **Based on**: **Stereo mix** or **Separated tracks**.
5. Check the **Low-end control**. 50 % usually fits.
6. Choose the strength of the **Spectral filter** or turn it off.
7. If you want the song to be louder, choose a method for the **Maximizer**.
8. If the song is for TikTok, turn on the **TikTok optimization**.
9. Choose the **Loudness**: that of the preset or a fixed target such as **Streaming**.
10. Play the song and listen to what the controls do. See [Listen live](#listen-live).
11. Click **Master**.

Mastering runs in the [queue](../queue/). You can close the window and carry on working. The window shows the current step and, while the master is being rendered, the progress in percent. Stop it with **Cancel** in the window or in the queue. Once it is done, the song plays the master automatically. The song row then shows **✓ Master** instead of **Master**. Clicking it opens the same window.

## Listen live

You hear changes while the song plays, without mastering it first. **Live** is on when you open the window:

1. Start the song in the player of the window. Or click **Preview passage** to loop the loudest 20 seconds.
2. Change the preset, style or controls. You hear it right away.
3. Under **Listening version**, switch between **Original** and **Master**. The song carries on from the same position.
4. Click **Match loudness** if one version only wins you over by being louder. The app then turns the louder one down while you listen. The export does not change.
5. If you like it, click **Master** or **Master again**. Only then is the master made.

The **Master** meter shows the level on the left and right, plus the loudness at the moment (**LUFS-M**) and since the last change to the sound (**LUFS-I**).

**Live is an approximation.** The app simplifies low-end control and spectral filter for it, computes the dynamic EQ and exciter exactly as in the master, and the final loudness is only known after mastering. For a closer comparison, turn **Live** off and click **Preview passage**. The app then renders the passage with the same steps as the master, and both versions play equally loud. Only the loudness target and limiter are added later, in the master.

With separated tracks, you hear the stereo mix until the song has been separated for the first time. Listening does not separate anything.

## Which preset?

| Preset | Direction |
| --- | --- |
| **Balanced** | Rounds off tone, width and loudness without drawing attention |
| **Punchy** | More bass, denser and louder, harder hits |
| **Warm** | More low mids, softer highs and hits |
| **Clear** | Tidy mids, more detail |

A preset is a target, not a fixed effect. The app only corrects what differs from it, and only within limits. How much you notice therefore depends on the song. Feel free to try several.

## Style

Every style has its own target curve for the tonal balance: roughly how much bass, mids and highs a finished mix of that style has. The app measures the song and compares it with this curve. The preset stays the sound character on top.

| Style | Target curve compared with Neutral |
| --- | --- |
| **Neutral** | Suits every song, the presets are tuned to it |
| **Pop** | A little more bass, brighter presence and more air |
| **Electronic/Club** | Clearly more low bass, a little more air |
| **Rock** | Less low bass, highs about as Neutral |
| **Hip-hop** | The most bass, darker highs |
| **Acoustic** | Less low bass, natural highs |

**Automatic** reads the style of the song first, then the prompt, then the description, and takes the style named there first, such as "trip-hop" or "punk". Negated ones such as "no rock" do not count. If it finds none, it takes **Neutral**. What it detected is shown in brackets. If that does not fit, choose the style yourself.

**Style strength** sets how far the style may go beyond the limits of the preset. At 0 % it only acts within them: with **Balanced**, the bass of the stereo mix then stays untouched and presence and air are never lowered. The higher the strength, the further the style may pull the song its way, up to 3 dB per band at 100 %, but never past its curve. So a hip-hop song with too little bass gets more bass even with **Balanced**, and dark styles may take back presence and air. A song that already fits the curve stays unchanged at any strength. **Neutral** ignores the strength and sounds as before.

**Punchy** and **Warm** also bring more bass, and so does the proposal for the drums with separated tracks. The bass track keeps its tone and is only evened out.

## Own curves

If you like the tonal balance of certain songs, compute your own target curve from them:

1. In the **Master** window, click **+** next to **Style**. This opens **Own curves**.
2. Give the curve a name.
3. Tick songs from the library or choose recordings from your computer with **Add files …**. You can mix both, up to 20 songs.
4. Click **Compute curve**. **Stop computing** ends the measurement.

The new curve then appears under **Style** and is already selected. Several songs count the same, however loud or long they are. Style strength and limits apply as with every style: your song moves towards the curve but is not bent out of shape.

From version 0.6.0, a new curve also remembers how wide its songs sound. It is then marked **with width**, and the master aims for that width instead of the one of the preset. The app only widens: if your song is already wider, it stays that way. Older curves keep the width of the preset. Compute them again if you want to use the width.

Only the curve and the width are stored on your device, not the songs and not where they came from. You can rename and delete curves in the same window. Finished and waiting masters keep their curve even then. For a new master with a deleted curve, choose another one.

WAV, MP3, FLAC, M4A and Ogg Vorbis work, up to 250 MB and 30 minutes. FLAC, M4A and Ogg go up to about 11 minutes.

Use complete songs in good quality, with full highs and at a normal level. If even one of them ends below 17 kHz, like many MP3s with 128 kbit/s, the master leaves presence and air of your song unchanged. The same goes for very quiet recordings whose highs lie in the noise.

## Low-end control

If the bass booms or single low notes are much louder than others, the **Low-end control** evens that out. It compares everything below about 120 Hz with the target curve of the style or your own curve and only lowers what lies clearly above it, by at most 6 dB at 100 %. A song with a fitting or thin low end stays as it is. The attack of the kick is kept.

- With **Separated tracks** it only acts on the bass, with **Stereo mix** on bass and kick together.
- At 0 % it is off.
- If your own curve lacks low notes that your song has, it does nothing.
- If you mastered the song before this feature existed, it starts at 0 %, because your master was made without it. Raise it if you want to use it next time.

You hear the difference best on headphones or large speakers. Small speakers barely reproduce notes this low.

## Stereo mix or separated tracks?

- **Stereo mix** treats the song as a whole. This is faster and needs no other model.
- **Separated tracks** splits the song first and treats vocals, drums, bass and other accompaniment one by one. The first run takes longer. For further attempts on the same song, the app uses the tracks again.

Separated tracks need the **HTDemucs** separation model with four tracks. If it is installed, separated tracks are preselected the first time. If it is missing, **Manage separation models** takes you straight to the installation. On a Mac with Apple silicon, the **audio.cpp** engine is enough for this from version 0.6.0, without PyTorch. [Separate a song into stems](../../stems/separate/#set-it-up-once) explains how to set it up.

If you have already separated the recording with HTDemucs into four tracks, the app uses those tracks. A separation engine no longer has to be installed for this.

If the separation fails, the app masters the song in stereo and says so in the result.

The tracks take up about 85 MB per minute of music. The app only keeps them for the last song mastered this way, and also deletes them when you remove the master or permanently delete the song.

### Adjust mix

Under **Adjust mix**, every track has a channel of its own: vocals, drums, bass and other accompaniment. Instrumentals have no vocals channel. With **Stereo mix**, the channels are inactive.

- **Volume:** The fader turns the track down or up by as much as 3 dB. For bigger changes, use the [mixer](../../stems/mixer/).
- **Compression**, **Lows**, **Mids** and **Highs:** The app measures the tracks and proposes values that suit the preset and style. Very dynamic tracks are evened out a little, dull or booming ones get a little EQ. Whatever already fits stays as it is.
- **Details:** This holds threshold, attack, release and the frequencies.

For the drums you also set **Hit attack** and **Hit sustain**, each up to 4 dB louder or 6 dB quieter. More attack makes kick and snare strike harder, less makes them softer. Less sustain makes the hits shorter and drier, more lets them ring longer. This works the same for loud and quiet hits. With **Punchy**, the app proposes a little more attack and a little less sustain for drums that hardly stand out, with **Warm** the opposite for very spiky drums. With these two presets the app also shapes the whole song a little, without a control of its own.

**Restore proposal** resets a track. The master remembers your values, so they are there the next time you open the window.

Proposals are available once the song has separated tracks. A finished stem project of the same recording is enough if it was separated with HTDemucs into four tracks. Otherwise master the song with separated tracks once first. The first master uses the proposals, and then you can fine-tune.

The controls are limited on purpose. Every separated track carries a little of the other tracks, and strong changes would make that audible.

## Spectral filter

The filter lowers booming notes, narrow resonances and harsh highs only where they stand out. You can choose **Off**, **Gentle** or **Strong**. It does not specifically target the kick or deep bass.

With separated tracks, **Strong** also tames harsh S and other hissing sounds in the vocals. A voice without them stays practically unchanged.

## Exciter

If a song sounds dull, the **Exciter** gives it new harmonics. An EQ can only raise highs that are already there. The exciter creates them from the range between 2.5 and 8 kHz.

At 0 % it is off, which is the default. At 50 % the highs from 9 to 16 kHz get about 4 dB louder, at 100 % about 8 dB. Too much sounds harsh or metallic. It does not suit every song, so the app does not propose it. Start with a little and compare with the original.

## Dynamic EQ

The **Dynamic EQ** lowers a range only while it gets too loud, such as a harsh voice in loud passages. It never raises anything and is off while no band is set. You find it under **Advanced**.

1. With separated tracks, choose the whole song or one track under **Acts on**. With the stereo mix, it always applies to the whole song.
2. Click **Add band**. Each choice can have up to three bands.
3. Set the frequency and the **Q (width)**. A low value covers a wide range, a high one a narrow range.
4. Lower the **Threshold from loudness** until the band steps in at the unwanted passages.
5. Limit how much it takes away with **Most reduction**, 6 dB at most.

The app makes no proposals for this. Listen live while you adjust it.

## Maximizer

The maximizer makes the master up to 3 dB louder. The default is **Off**, which keeps the loudness of the preset. With a [loudness target](#loudness) it only decides how peaks are treated. The three methods treat loud peaks differently:

| Method | What happens to peaks |
| --- | --- |
| **Adaptive** | Lowers the level briefly and recovers right after a single peak |
| **Soft clip** | Rounds off short peaks instead of lowering everything around them. This adds overtones. With the **Loud** target it audibly saturates, which can serve as a stylistic effect |
| **Multiband** | Lowers only the range that causes the peak, such as the kick |

Louder is not automatically better. With a finished master, original and master play equally loud in the app. You therefore hear the gain in loudness in the exported file and, approximately, live while **Match loudness** is off.

## Loudness

The default is **Preset**: the master gets the loudness of the preset, up to 3 dB more with the maximizer. If the limiter would have to work too hard for it, the master stays quieter. The app hits the other targets within 0.5 LU, as long as that takes no more than 12 dB of limiting:

| Target | Loudness | Peaks at most | For |
| --- | --- | --- | --- |
| **Streaming** | −14 LUFS | −1 dBTP | Spotify and similar services |
| **Apple Music** | −16 LUFS | −1 dBTP | Apple Music with Sound Check. A guide value, Apple states no official figure for music |
| **Loud** | −9 LUFS | −2 dBTP | A dense, loud master, for club and pop |

To get there, the limiter may work hard. The result shows the loudness reached, the highest peak and the estimated **Limiting**: by how many dB the loudest passages and single peaks were lowered. Above 8 dB, or above 15 dB for single peaks, the app warns that you may hear it as distortion or pumping. If it cannot reach the target even with 12 dB of limiting, the master stays quieter and the result tells you so. Then choose a quieter target or try **Soft clip**, which usually needs less limiting for the same loudness.

## TikTok optimization

TikTok compresses uploaded videos once more. Cymbals, reverb and wide highs can turn metallic, even if your own video sounds clean. The **TikTok optimization** leaves out what suffers most. It is off at first.

When you turn it on, **Highs in mono** is selected and the **Loudness** switches to **Streaming**. You can change both afterwards.

| Level | What happens | What it costs |
| --- | --- | --- |
| **Full stereo** | The app does not widen the song and leaves out highs above 16 kHz | The least, but it also helps the least |
| **Highs in mono** | Everything above about 5 kHz also sits in the center. Recommended | Cymbals and reverb sound narrower |
| **Fully mono** | The whole song is mono | The whole stereo image, but it helps the most |

This can soften the metallic sound, but there is no promise. The values are guide values of the app and not a TikTok specification. Use this master only for TikTok, and master the song without the optimization for other services.

A song has only one master per quality level. If you need both versions, [export](../export/) the first one before you master again.

## Your own VST3 effect (Labs)

On Macs with Apple silicon and on Windows x64, you can add one of your own VST3 effects to the master. **This is experimental:** so far it has only been tested with example plug-ins, not with any purchased one, and on Windows only in automated tests.

1. Under **Settings → Labs**, turn on **VST3 effects in mastering and mixer** and save.
2. In the **Master** window, click **Search for effects** under **VST3 effect**. The app searches the usual plug-in folders and briefly loads every VST3 plug-in.
3. Choose an effect and click **Open window**.
4. Play the song or the passage and adjust the effect. You hear it live.
5. Click **Master**.

If the song already has an effect from an earlier master, the app only loads it when you click **Enable live**. If you see **VST3 late · Bypassed**, the plug-in cannot keep up while you listen, and you briefly hear the mix without the effect.

The effect works after the tone shaping and before loudness and limiter. The master is then always stereo, and any tail beyond the end of the song is cut off. If the plug-in is missing later or crashes, mastering stops with a message and the old master stays.

Single tracks get an effect [in the mixer](../../stems/mixer/#your-own-vst3-effect-for-each-track-labs). You can use one effect per master, with a stereo input and a stereo output. Instruments do not work. Plug-ins the app could not load are listed under **Unusable plug-ins**. **Check again** gives one another try, for example if it is waiting for a license.

:::caution
Plug-ins are third-party code and run in a process of their own, without a sandbox. Only use plug-ins you trust.
:::

## Compare with the original

Once the master is done, you switch between **Original** and **Master** under **Listening version** in the song details. The player carries on from the same position without a pause.

In the app, both play equally loud. This way you compare the sound and not the volume.

The version you choose is also used for the [export](../export/), the ZIP and [phone access](../../settings/phone/), at full loudness. This includes **Without conversion** in the download menu. To save the untouched original, first set the **Listening version** to **Original** in the song details. The choice in the **Master** window is only for listening and does not change the export.

Stem separation, remix, extending and audio analysis always work with the original.

## Spectral filter and maximizer in the mixer

Both are also available in the [mixer](../../stems/mixer/) if you prefer to work on a song track by track.

### Filter a single track

1. Choose **Spectral filter** in the **⋯** menu of the track.
2. Choose the **Strength**: **Gentle** or **Strong**.
3. Click **Audition selection** and compare **Before** and **After**.
4. Click **Process entire track**.

If the filter should only work in one place, choose **Selection** under **Apply to** and mark it. The app creates a replacement track. **⋯ → Restore raw stem** takes you back to the original.

On single tracks, the filter only lowers narrow resonances and harsh highs, not booming notes. If the bass booms, use the [dynamic EQ](../../stems/repair/).

### Make the whole mix louder

Choose a method on the **Master**: **Adaptive**, **Soft clip** or **Multiband**. With **MAX** you raise the mix by up to 12 dB. A second click on the method turns the maximizer off again.

It works behind the master fader, applies to playback and mix export, and is saved with the mix. Unlike in mastering, you hear the gain in loudness right away here. So start with a little.

## Master with MCP

An AI assistant can also master your songs [with MCP](../../settings/mcp/), using the same settings as the window. It can switch between original and master too. Removing a master needs a confirmation first. Only you can choose a VST3 effect, in the app. A master made with MCP never has one.

It helps to name the preset and what the master is based on, for example: *Master the song with separated tracks and the Warm preset.* Here too the app detects the style itself, but you can name one, and the style strength and low-end control as well. Mention it if the song is for TikTok, so it can use the **TikTok optimization**. It can also set the exciter, the dynamic EQ, the compressor and EQ of single tracks and the attack and sustain of the drums, within the same limits as the window. If the song already has separated tracks, it can start from the proposals of the app and change only what you want. It computes own curves from songs in your library, renames them, and deletes them once you agree. If a Flash song should also get a higher quality, have it raised first and mastered afterwards. [The technical guide explains the steps and tools](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.5.2/docs/mcp.md#song-hochrechnen-und-mastern) (in German).

## Master again or remove

Use **Master again** to try other settings. The new master replaces the old one as soon as it is done. If you cancel or something goes wrong, the old one stays.

**Remove master** at the bottom of the window deletes the master. The song then plays the original again.

If a Flash song has several [quality levels](../../music/flash/#raise-the-quality-later), a master belongs to only one of them. When you switch levels, you master the other one separately if you need to.

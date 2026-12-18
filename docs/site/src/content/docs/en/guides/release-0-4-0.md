---
title: 0.4.0 · 4u
description: All changes since 0.3.0 across the studio, music models, LoRAs, stem separation, appearance and Labs.
draft: true
sidebar:
  order: 1
---

Since 0.3.0, you can extend songs, turn images into music suggestions and use LoRAs. This release also adds separation into up to 53 instrument stems, a theme made from your own image and a new Labs section for unfinished features.

[All commits between the release tags](https://github.com/rabbitfiremediacreation/music-generator-desktop/compare/v0.3.0...v0.4.0)

## Studio and generation

- **Examples** next to the prompt field inserts a complete prompt with matching style tags: Indie Rock, Lo-Fi or Acoustic Folk. Edit anything before you generate. If an example replaces your own text, an icon next to it brings your text back.
- **The dice** now writes full music descriptions covering groove, instruments, structure and sound. Instrumental prompts contain no vocal directions. This also applies to Remix and the mobile web app.
- **Prompt and style** are separate fields for every music model. **Copy settings to the form** in the song menu restores both.
- **Advanced settings** follow the selected model, with matching defaults and limits.
- **Negative prompts** describe what a model should avoid. ACE-Step uses them while its language model plans the song, Stable Audio 3 and Mimetic A0 during synthesis. They only take effect with active CFG guidance.

![Studio with the Indie Rock example inserted and matching style tags.](../../../../assets/screenshots/0.4.0/examples.webp)

*0.4.0 development build with sample data, German interface.*

[#342](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/342) · [#343](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/343) · [#358](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/358) · [#391](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/391)

### Extend songs

Choose **Extend song** from a song's **•••** menu to add a continuation with ACE-Step, up to a total length of ten minutes. The original stays unchanged.

- The automatic transition looks for a quiet ending and crossfades into the continuation there.
- A manual cut point lets you set the transition yourself. You can listen to the five seconds before it.
- You can also keep the full original and append the continuation directly.

This feature is experimental. A consistent voice and an on-beat transition are not guaranteed. It supports 48 kHz, 16-bit stereo WAV files.

![Form for extending a song with extra seconds, crossfade and transition.](../../../../assets/screenshots/0.4.0/song-extension.webp)

*0.4.0 development build with sample data, German interface.*

[#384](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/384)

### Music from images

Choose one to five images of a scene in the studio. A local vision model looks at them together and suggests two instrumental pieces. Music is only created once you apply a suggestion and click **Generate**.

Image analysis is off by default. Install the optional model (about 1.55 GB) under **Settings → Models → Text & images**. Your images stay on your computer and are not saved in the library. MCP clients can use the same analysis through `suggest_music_from_images`.

![Five scene images and two music suggestions based on them.](../../../../assets/screenshots/0.4.0/music-from-images.webp)

*0.4.0 development build, German interface. The suggestions come from a local model run.*

[#387](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/387)

### Audio analysis

In addition to WAV and MP3, analysis now accepts FLAC, M4A (AAC and ALAC) and Ogg Vorbis in the studio, through phone access and over MCP. No extra software is needed. Opus is still rejected. Files can be up to 60 MiB. The new formats are also limited to just over eleven minutes of stereo at 48 kHz.

[#390](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/390)

## LoRAs

LoRAs are small add-on weights that steer the sound of a model. Search for them on Hugging Face in the model manager, download them and set their strength per song. Before queueing, the app checks that the LoRA fits the selected model. It saves the version and strength with the job.

- **ACE-Step 1.5** supports LoRAs in Studio and Remix.
- Apple Silicon adds **YuE2 3B**, **HeartMuLa 3B**, **Stable Audio 3** (including DoRA) and **MusicGen Small**. YuE2 can combine two LoRAs, each with its own strength, for its two phases. HeartMuLa and Stable Audio 3 need a GGUF profile.
- A bundled catalog shows reviewed suggestions for the selected model, with license, version and review details. It is still small, and some models have no suggestion yet.
- **DiffRhythm 2** remains an experimental Linux CUDA profile. **MiniMax-Music3** is prepared for LoRAs and remains disabled.

![LoRA suggestion for ACE-Step Standard SFT with license, version and search.](../../../../assets/screenshots/0.4.0/lora-suggestions.webp)

*0.4.0 development build with the bundled catalog, German interface.*

[#359](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/359) · [#360](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/360) · [#361](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/361) · [#362](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/362) · [#363](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/363) · [#364](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/364) · [#365](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/365) · [#369](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/369)

## Stem separation and mixer

- **MVSep Mega 53** separates recordings into up to 53 individual and aggregate stems, from kick and snare to saxophone and lead vocals. Select only the stems you need.
- The mixer combines large projects into collapsible groups with their own controls. **Clean up stems** preselects quiet tracks, and **Merge tracks** combines several into one.
- On Apple Silicon, HTDemucs and HTDemucs 6s can optionally run with **audio.cpp** on Metal. PyTorch remains the default. Choose the engine under **Settings → Models → Separation models** or in the separation wizard.
- On Windows, setting up Demucs no longer stops after 30 seconds. Packages that have already been downloaded are kept after a timeout.

![Mixer with an expanded drums group from a Mega 53 separation.](../../../../assets/screenshots/0.4.0/mega-53-mixer.webp)

*0.4.0 development build with synthetic test audio.*

[#344](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/344) · [#346](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/346) · [#353](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/353)

## Your own image as a theme

Choose a JPEG, PNG or WebP background under **Settings → Appearance**. The app derives the colors for the studio, queue and mixer from it. A slider moves the colors closer to the image or towards more contrast.

![Image theme settings with detected image colors and the contrast slider.](../../../../assets/screenshots/0.4.0/image-theme.webp)

*0.4.0 development build with a bundled illustration, German interface.*

[#370](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/370)

## Labs: new lyrics on an existing melody

**Experimental.** The results do not yet match what we have in mind. Often either the lyrics or the melody fit, rarely both.

- The new **Labs** section in Settings contains features to try out. **Sing new lyrics to an existing melody** is off by default.
- Once enabled, **Generate AI track** in the mixer also offers **Vocals with new lyrics (Labs)**. Choose the vocal track that provides the melody, enter the new lyrics and set the vocal language.
- The new vocals are added to the mix as a separate track, and the previous vocal track is muted. **Undo** reverts both.
- The feature requires ACE-Step 1.5 SFT or XL SFT.

![Labs setting switched on, with the note about its experimental state.](../../../../assets/screenshots/0.4.0/labs.webp)

*0.4.0 development build, German interface.*

[#392](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/392) · [Measurements and limitations (German)](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/main/docs/issue-253/README.md)

## Fixes

- **Setup:** The assistant no longer suggests ten seconds of music prematurely on Macs with Metal. The Intel version explains that it only uses the CPU and points Apple Silicon Macs to the right version.
- **Queue:** After you cancel an ACE-Step job, the app waits for it to end before starting the next one. The history also shows failed and cancelled jobs.
- **Updates:** Dev and Nightly installations stay on their update channel. **About the app** shows the version and channel, and you can return to Stable. Unchanged engines are no longer offered as updates.
- **Library:** The delete confirmation stays open for five seconds.
- **Instrumentals:** ACE-Step no longer saves a vocal language for instrumental songs.
- **Cleanup:** At startup, the app removes leftovers from interrupted engine installations. The quit dialog shows its buttons in the app language.

[#345](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/345) · [#347](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/347) · [#354](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/354) · [#355](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/355) · [#356](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/356) · [#357](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/357) · [#368](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/368) · [#383](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/383) · [#388](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/388)

## Builds and documentation

Changes that only affect documentation or CI no longer trigger package builds. A weekly run checks the LoRA catalog against Hugging Face. The 0.3.0 documentation, studio tour and video link were published after the last release.

[#249](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/249) · [#338](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/338) · [#369](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/369) · [#375](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/375)

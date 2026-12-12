---
title: 0.3.0 · fairydust
description: Changes since 0.2.0 across the studio, music models, mixer, library, MCP and desktop platforms.
sidebar:
  order: 2
---

**29 November 2026.** Since 0.2.0, the studio has gained Remix, local stem separation and a multitrack mixer. Additional engines generate vocals, instrumentals, short audio clips or MIDI.

[All 242 commits between the release tags](https://github.com/rabbitfiremediacreation/music-generator-desktop/compare/v0.2.0...v0.3.0)

**Video:** [0.3.0 “fairydust” overview on YouTube](https://youtu.be/31z7_N-XWLc) (in German)

## Studio, generation and playback

- **Create, Remix, Mix and Queue** have dedicated views. Open a finished WAV song in Remix from its library menu, or choose a WAV file. Change the prompt, style or lyrics for a new arrangement. The shared queue distinguishes songs, separations, exports and downloads. The studio stays responsive while preparing a remix.
- For ACE-Step, a fixed song seed also determines the language-model seed. Repeating a take requires the same input, models, engine version and backends. Offline generation can finish when the title model is missing. Cancelling a job can no longer accidentally delete a song that has just finished.
- Collapsing the lyrics field preserves vocal mode. Retrying from the mobile web app also respects an explicit request for vocals. The style suggestions now include *funky house*, *groovy bassline* and *disco strings*.
- The audio picker offers analysis or reference audio according to the model. Analysis accepts WAV and MP3. The app asks for confirmation of permission to use an external recording. Analysis and synthesis transfer binary audio with fewer copies.
- The player respects Space on focused controls and labels play and pause correctly. Waveform seeking on Linux uses decoded audio. The player reports decoding failures and releases Web Audio resources. A rendering error in one workspace leaves the rest of the interface usable.

[#82](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/82) · [#107](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/107) · [#108](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/108) · [#109](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/109) · [#111](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/111) · [#112](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/112) · [#114](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/114) · [#116](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/116) · [#118](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/118) · [#149](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/149) · [#153](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/153) · [#154](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/154) · [#162](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/162) · [#171](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/171) · [#174](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/174) · [#192](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/192) · [#197](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/197) · [#239](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/239) · [#241](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/241) · [#244](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/244)

## Engines, models and storage

- **ACE-Step** remains available on macOS, Windows and Linux. Install or update engines separately, or import a matching engine ZIP. Installed engines remain usable when an update is available. The model catalog identifies families, compatible quantizations, platform support and minimum RAM. A token can be saved for supported Hugging Face downloads.
- **Apple Silicon:** HeartMuLa generates vocals from lyrics, Stable Audio 3 produces instrumentals and sound effects, and MuLaCover remixes reference audio. These audio.cpp profiles require at least 64 GiB of unified memory. YuE2 3B supports editable arrangements and requires at least 16 or 20 GiB depending on precision. Mimetic A0 generates short clips with at least 16 GiB. Text2midi produces exportable MIDI on CPU with at least 8 GiB and works with macOS sandbox folder access.
- **Preview and evaluation:** Magenta RealTime 2 and AudioCraft (MusicGen and MAGNeT) are optional Apple Silicon preview engines. DiffRhythm 2 is a separate noncommercial Linux CUDA evaluation profile. MiniMax-Music3 is cataloged and remains disabled pending licensing and offline CUDA acceptance.
- Change the model folder directly in Settings, reuse an existing collection without downloading starter models again, or move managed models into a selected destination folder.

[#135](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/135) · [#136](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/136) · [#137](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/137) · [#138](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/138) · [#139](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/139) · [#141](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/141) · [#142](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/142) · [#143](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/143) · [#144](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/144) · [#145](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/145) · [#148](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/148) · [#156](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/156) · [#175](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/175) · [#193](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/193) · [#194](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/194) · [#223](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/223) · [#228](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/228) · [#229](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/229)

## Stem separation, mixing and export

- Separate library songs and imported audio locally with Demucs. HTDemucs produces four stems, and HTDemucs 6s adds guitar and piano. Choose a time range, segment length, overlap and outputs. A residual track is included by default to reconstruct the source. Resampling now rounds frame counts correctly. Apple Silicon can use the GPU through PyTorch MPS. Windows and Linux use the CPU.
- The mixer adds solo, mute, pan, stereo width, EQ, dynamics, effects returns, looping and original/mix comparison. Add audio layers or generate an instrument part. Spectral repair, de-click and de-crackle let you audition a replacement and keep the original track.
- Save mix versions and choose what to do with unsaved edits when leaving. Back also closes the separation dialog. Editing the track list reuses decoded audio. Export individual tracks, the master mix or an aligned stem ZIP with a manifest. WAV supports 16/24-bit PCM and 32-bit float at 44.1 or 48 kHz.

![Four track channels and the master fader in the Classic mixer.](../../../../../../screenshots/fairydust/mix.webp)

*Capture from 0.3.0 with sample data.*

[#158](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/158) · [#160](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/160) · [#161](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/161) · [#162](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/162) · [#177](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/177) · [#191](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/191) · [#224](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/224) · [#230](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/230) · [#238](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/238) · [#240](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/240) · [#246](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/246)

## Library, artwork and usage terms

- The desktop library pages through large collections. Song rows show artwork with playback controls, the model used and known usage terms. The optional local SDXS model generates artwork for one song, fills missing covers in a batch or creates covers automatically for new songs.
- Review the model license and usage terms before downloading weights, and the individual song’s terms before export. Supported audio formats embed model provenance and usage terms as metadata. Export the original or WAV, choose MP3, or use AAC and Ogg/Opus with an available encoder.
- The library database now uses versioned SQLite migrations and takes a database snapshot before changing the schema. Concurrent opens retry when enabling write-ahead logging.

[#115](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/115) · [#170](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/170) · [#172](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/172) · [#173](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/173) · [#176](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/176) · [#181](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/181) · [#182](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/182) · [#237](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/237)

## Phone access and MCP

- Paired phones and MCP clients use verified HTTPS on the LAN. Phone pairing prefers a usable LAN IPv4 address, and MCP setup helps select a reachable endpoint. The HTTP setup page no longer receives the access key. The mobile web app polls a compact library change summary and identifies separation and export jobs in the queue.
- MCP clients can select a model per job, separate stems, save mixes, generate layers, audition repairs and export MP3. Support for MCP protocol `2026-07-28` adds elicitation, tasks, skills and cache hints. The desktop backend handles selection of export destinations and library folders.

[#113](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/113) · [#117](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/117) · [#119](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/119) · [#123](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/123) · [#151](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/151) · [#161](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/161) · [#183](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/183) · [#226](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/226) · [#227](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/227)

## Appearance, platforms and updates

- Studio and mixer support selectable themes, including Fairy Forest, the theme for this release. Desktop translations and the unsaved-mix confirmation cover all twelve interface languages. macOS gains a localized application menu.
- Windows restores the saved window position on the destination monitor. If the main window stays black on startup, the app can recover native window visibility while preserving focus.
- Stable, Dev and Nightly (Daily) have separate update channels. Stable macOS updates use signed, notarized packages and Sparkle. Preview builds can ship with optional Sparkle updates. GitHub retains the two most recent releases of each preview channel.

![Fairy Forest studio with ferns, a pond and a fawn.](../../../../../../screenshots/fairydust/feenwald.webp)

*Capture from 0.3.0 with sample data.*

[#83](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/83) · [#122](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/122) · [#146](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/146) · [#147](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/147) · [#149](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/149) · [#150](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/150) · [#152](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/152) · [#157](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/157) · [#242](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/242) · [#248](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/248)

## Builds, tests and documentation

- Packaging fixes cover macOS and Windows. Linux CUDA builds reuse verified native components, and PRs build the targets required to merge. External Actions are pinned to commit SHAs, macOS signing runs separately and native runtime reuse is restricted to trusted builds.
- New QA records cover release acceptance, ACE-Step listening tests, lyrics checks and seed reproducibility. HTTPS, library and mixer tests were stabilized for slower runners. Documentation updates include hardware and platform requirements, plus the 0.2.0 download links and installation videos added after that release.

[#82](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/82) · [#86](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/86) · [#90](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/90) · [#110](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/110) · [#120](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/120) · [#123](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/123) · [#154](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/154) · [#157](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/157) · [#159](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/159) · [#163](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/163) · [#191](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/191) · [#222](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/222) · [#231](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/231) · [#235](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/235) · [#236](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/236)

[Platform and engine requirements](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.3.0/README.md#engines-und-voraussetzungen-in-030) · [MCP setup](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.3.0/docs/mcp.md)

## Downloads and preview builds

[Download stable 0.3.0](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.3.0) · [Installation guide](../installation/)

[Dev](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases?q=develop&expanded=false) follows new changes on main. [Nightly](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases?q=daily&expanded=false) is the daily preview build, listed on GitHub as **Daily**.

# Music Generator Desktop

Version **0.5.2 · CyberTek**, 28 December 2026. [Release notes](https://rabbitfiremediacreation.github.io/music-generator-desktop/en/releases/0-5-0/) · [Studio tour](https://rabbitfiremediacreation.github.io/music-generator-desktop/en/#features)

![Four-track project in the 0.3.0 Classic mixer, shown with sample audio](screenshots/fairydust/mix.webp)

## Start

Download the bundle for your platform from [Releases](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases):

| Platform | Bundle | Requirements |
| --- | --- | --- |
| macOS | `Music-Generator-VERSION-macos-arm64.dmg` or `.zip` | Apple Silicon, macOS 14+ |
| Windows | `Music-Generator-VERSION-windows-x64.msi` or portable `.zip` | Windows 10/11 x64, current GPU driver |
| Linux Vulkan/CPU | `Music-Generator-VERSION-linux-x64.AppImage` | x64; Ubuntu 22.04 or compatible newer distribution, current GPU driver |
| Linux NVIDIA CUDA/CPU | `Music-Generator-VERSION-linux-x64-cuda.AppImage` | x64; same Linux baseline, supported NVIDIA GPU and driver 570.124.06+ for CUDA |

On Windows, open the MSI and follow the installation wizard (administrator permission is required). Start Music Generator from the Start menu or remove it through Windows Settings → Apps. The MSI includes Visual C++ DLLs, the shared title and MP3 helpers, and pinned WebView2. Later MSI versions upgrade the installed app using a stable upgrade code. Engines, models, songs and settings are stored in user data folders.

Windows Installer runs under [Redirection Guard](https://github.com/tauri-apps/tauri/issues/16642), and an app it launches inherits this protection. The app and its engines could then not follow links created by a normal user and failed with `os error 448`. A release build therefore checks the protection at startup. If it is active, the app asks the desktop shell to start it once more with the same arguments and closes. The new process carries `--restarted-by-desktop` as its first argument and never restarts again. If the handover fails, the app continues normally. Helper modes and development builds do not restart.

For the portable download, extract the complete ZIP and open Music Generator. Keep the Windows EXE, `engine` and `WebView2` directories together. On Linux run `chmod +x Music-Generator-*.AppImage` once and open the AppImage. If FUSE is unavailable, run `./Music-Generator-VERSION-linux-x64.AppImage --appimage-extract`, then `./squashfs-root/AppRun`.

On macOS you can instead open the DMG and drag Music Generator onto its Applications shortcut (or copy it into another folder). Eject the disk image and open the copied app. The DMG contains the same sealed `.app` as the ZIP and does not run an installer. Both downloads include a SHA-256 file. CI verifies the read-only disk image, copies its app into a relocated folder, ejects the image and tests the copied app's signature, engine files, engine startup and shutdown.

Starting the macOS app from a positively identified, read-only disk image now stops at the startup window before opening the library, checking models or starting an engine. The localized installation instructions ask you to quit, drag the app onto Applications, eject the DMG and launch the copy. Only Quit and the window's close control are available; there is no Continue, Retry or remembered dismissal. Copying the app into a regular user folder or onto an external drive is also supported.

Detection uses the containing mount's read-only flag and native Disk Arbitration device model/protocol, including the original mount behind App Translocation's `nullfs` mirror. A `/Volumes/` prefix, volume name, removable drive or read-only filesystem alone is insufficient. Writable images remain usable. A renamed image or custom mount point is still detected. Raw development executables and other platforms retain normal startup. If metadata cannot be determined, startup is allowed and a diagnostic is written to standard error; this avoids blocking a regular installation on incomplete metadata. The decision is cached for the process and checked again on the next launch. No extra sandbox entitlement or installation helper is required.

macOS uses its native red/yellow/green window controls on the left. Windows and Linux use the custom minimize/maximize/close controls on the right. The title bar is draggable, and the layout fills the window at every supported size.

Apple Silicon builds target macOS 14.0 (Sonoma), including the Rust app, supervisor, ACE-Step engine and title helper. Metal acceleration remains enabled. The CI runner is macOS 15; its OS/SDK version is separate from the deployment target. Bundle verification rejects any Mach-O binary whose minimum OS exceeds the target and checks the app's `LSMinimumSystemVersion`. The only exceptions lie in `macos26` folders: second builds of the MLX engines, which the app uses from macOS 26.2 on. The LoRA trainer for ACE-Step is one of them and part of every build, so building for Apple Silicon needs CMake, the macOS 26.2 SDK and Xcode's Metal toolchain. `MUSIC_GENERATOR_MLX_XCODE` names a second Xcode if the default one is older. Engine recipe hashes include the target policy so cached binaries built for macOS 26 are rebuilt. A successful build on newer macOS does not replace GUI/audio and real generation acceptance on macOS 14 and 15. Existing release downloads must be rebuilt before they gain this compatibility.

The pinned ACE-Step source needs one compatibility patch with current Xcode: floating-point `std::from_chars` is available only on macOS 26+, even when the newer libc++ headers declare it. The macOS preparation step applies `scripts/desktop/patches/acestep-macos-compat.patch` to select the engine's existing locale-independent parser for older deployment targets. Patch changes invalidate the engine cache; an upstream source mismatch fails the build rather than silently omitting the fix.

Intel Macs are no longer built. [0.4.1](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.4.1) remains their final version; see [Final Intel feed](#final-intel-feed) for how its installations keep working.

Stable macOS packages require Developer ID signing and notarization. Windows SmartScreen can display a first-launch warning. ACE-Step runs without a separate Python installation. HTDemucs stem separation with standard settings uses the audio.cpp engine package and needs no Python either. The optional PyTorch runtime for MVSep Mega 53 and custom settings requires Python 3.12 on Windows and Linux. GPU drivers are supplied by the operating system/vendor, not by this app. Windows ships WebView2 app-locally. On Windows 10 the app applies Microsoft's required read/execute permissions to that runtime directory; application data is not included in this permission change. Extract portable ZIPs onto a local writable drive, not a network share. The MSI applies the browser permissions during elevated installation so normal users can run the app from Program Files.

## Repeat a generation with a seed

For ACE-Step, enter a seed under **Advanced** in the Studio. With the same prompt, settings, model files, engine version and compute backend for both stages, repeated jobs send the same seeds. The app sends the song seed to synthesis and its low 32 bits to the language model. If the language model retries, it advances its seed by one within the 32-bit range. The song's result metadata stores the language-model seed that produced the selected audio codes and the retry seed when a retry was attempted.

Two instrumental runs requesting 10 seconds with seed `12345`, the 4B Q8 language model, Standard Q8 synthesis and Metal produced identical audio codes and WAV files. Results may vary even with a fixed seed and matching settings. For songs from versions that chose the first language-model seed separately, entering the old song seed may produce different audio. Leave the seed field empty to have the app choose a random song seed for each version. [Metal test results](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/112)

## Extend a song

ACE-Step renders the whole song again and the app restores the original up to the cut. On a GTX 1060 under Vulkan, the reference audio overflowed and the new part was silent. For such cards, turn on **Settings → Labs → Support for older or smaller graphics cards** on Windows or Linux. From the next song, engine processes on the graphics card then start with `--clamp-fp16`, which keeps intermediate values of the language model and the lyric and timbre encoders within the FP16 range. The setting is off by default and available in every build. macOS does not show it, and CPU processes always start without the switch. Leave it off on cards that do not need it: on an RX 6800 XT under Vulkan it made the language model repeat a few audio codes, so songs stuttered ([#609](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/609)), and an RTX 5060 Ti also produced broken songs with it ([#565](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/565)).

The app rejects a render with the wrong format, one that is too short, or one whose new part contains only zero samples. `logs/desktop.log` then records `Song extension rejected` with the reason `Format`, `Length` or `Silent`. A silent result has its own message, because another seed does not help. On Windows and Linux it points to the Labs setting while that is off; otherwise it asks for an error report.

## Automatic song titles

Leave the title empty to name the finished song with a shared local Qwen3-0.6B Q8 text model. Actual generated lyrics take priority over the music prompt, including their language; instrumental songs use the prompt. Manual titles, later renames and saved generation parameters remain unchanged. Audio analysis no longer inserts a random title. The title dice still explicitly chooses a random title.

The assistant downloads the approximately 640 MB title model alongside the chosen music models. Existing installations keep their saved fast startup: download/verify the title model separately in the ModelPicker, or let the first blank-title job fetch it. If title-model preparation fails, for example while offline, music generation continues and the finished song gets a random title and a visible warning. Cancelling during the download still stops the job. Partial downloads use the same checksum-verified resume path as music weights. Once downloaded, naming works offline. A manual title needs neither the title model nor its download. Downloading it does not change the active provider or sampling settings.

After music generation the app releases resident music weights, then runs a bounded CPU-only native `music-title` subprocess. It uses the same macOS sandbox inheritance and owned-process shutdown mechanism as the music engines. It has no network client or Python/Node dependency. If title inference fails, the song is still saved with a visible warning and can be renamed manually. Existing completed songs are never renamed or backfilled. The immutable model URL, revision and SHA-256, plus the pinned llama.cpp source archive hash, are recorded in `models/title-model.json`.

## Music from images

1. Open **Settings → Models → Text & images → Music from images** and choose **Install and enable** (about 1.55 GB). This also allows authenticated MCP clients to submit images when MCP is enabled. The [model manager](model-picker.md) can disable or remove this feature at any time when idle.
2. Select a music profile with instrumental generation and text prompts. Once the model is enabled, the Creator shows **Music from images** in the prompt row. Open it and choose one to five JPEG, PNG or WebP files. Reorder or remove frames to match the scene.
3. Choose **Suggest music**. The app analyzes the sequence together. Apply either suggestion to replace the prompt and style and switch to instrumental mode. Tempo and meter are applied when supported. Review the text and choose **Generate** to queue the music.

The desktop app reduces each image to a JPEG up to 512 pixels on the longest edge. The native `music-vision` helper receives decoded RGB pixels over a pipe, runs the local vision model and exits. It uses Metal on Apple silicon when available and CPU elsewhere. No image files are added to the library. Changing the sequence or duration, closing the section or cancelling discards pending suggestions. The [Resolve integration](mcp.md#musik-aus-bildern) uses the same analysis through MCP.

## Settings and remote access

Use **Settings → Models → Engines** and select **Install**, **Update** or **Remove**. Each entry shows the installed or available version. When there is an update, both versions are shown. Each download matches the application build, platform and architecture. For an offline install or an artifact from GitHub Actions, keep the engine ZIP's original name and select it with **Install engine from ZIP…**. The app checks the archive against the SHA-256 recorded in the application before activating it. It stores each engine under `engines` in the app's data directory, alongside the library database.

On Apple Silicon, the **PyTorch** engine package supplies one CPython 3.11 and PyTorch 2.7.1 installation for Mimetic A0 and Text2midi. The two models are downloaded separately. Updating to the shared engine removes the older standalone engine packages after activation. Removing PyTorch makes both models unavailable for generation and keeps their model files. On Windows and Linux, **audio.cpp**, **YuE2** and **Text2midi** are separate engine packages. [Supported graphics cards](model-picker.md#windows-and-linux-targets)

Apple Silicon Develop and Daily releases offer **Magenta RealTime 2** and **AudioCraft** as separate engine packages under **Engines**. You can install their model weights separately through the ModelPicker.

From 0.5.0, Apple Silicon builds offer two engine packages for ACE Music v1 Flash: the publisher's runtime and the experimental native engine. Their row under **Engines** shows the license before the publisher's runtime is downloaded. Neither package contains model files. [Contents and checks](ace-music-flash.md#macos-release-pakete)

Develop builds for Windows contain a **highly experimental** Vulkan engine for ACE Music v1 Flash. It is off by default. Turn it on under **Settings → Labs**, save, and open its window there. Daily and stable builds neither contain nor offer it. [Limits, test report and development build](ace-music-flash-vulkan.md)

Develop builds for Windows and Linux contain a second experiment of this kind, acemusic.cpp. It uses weights converted by a third party and generates songs of up to ten minutes. [Origin of the weights, limits and development build](ace-music-flash-acemusic-cpp.md)

**Models → Music generation → Add model** and the Creator show models for installed engines. When a newer app build includes updated engine packages, install those updates individually in **Engines**. While the selected model runs on an outdated engine, the model selection in the Creator, in Remix and for a new stem shows a short hint with a button that opens **Engines**. You can keep generating, and nothing is downloaded until you choose **Update**. The hint disappears after the update without restarting the app. The installed engine remains available until its replacement has been verified and activated. Updating or removing an engine keeps its downloaded model files for reuse. Reinstall the engine to make those models selectable again.

On **Models → Music generation**, installed music models show their status and disk usage. Apply Expert Mode under **General → App settings** to update the available choices. Save other pending settings with **Save**. Layout, language-model device selection and connection switches apply immediately.

**Phone access** is off by default. Enable it in settings or during setup, then pair the native iPhone app or mobile web app using its QR code. The web app requires checking and trusting this installation's local certificate before opening HTTPS or installing the PWA. Keep the computer awake and the desktop app running. See [phone access](phone-access.md) for pairing, ports and supported operations.

**MCP & integrations** exposes an optional authenticated service for AI clients on this computer or the local network. Its switch, key and client configuration are independent of phone access. See [MCP setup and tools](mcp.md).

**Report a problem** builds a template for a [GitHub issue](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues) from the user's description, the app version, the computer, the saved settings, the installed engines and the five latest errors. The page shows the whole template, copies it on request and opens an empty issue form in the browser. The app sends nothing and puts nothing into the address. Folder paths, user names in paths and common access keys are hidden; prompts, lyrics and titles are not part of the report, but an error message can contain a file name. **Settings → Labs → Debug tools for MCP** lets a connected coding agent read the same report and the logs and [draft an issue](mcp.md#fehler-untersuchen-und-melden). It is off by default and cannot be turned on through MCP.

## First-run assistant

The first page asks only for the language, the folders and an optional import. On Windows it also shows a detected NVIDIA driver problem, which never blocks the start. **Get started** saves them and opens the studio in Easy, where one button downloads the recommended model with its engine after showing the license. On Windows with a supported NVIDIA card it also installs a missing CUDA runtime, and Easy offers it later if the model is already there. **Advanced setup** continues with the hardware review, model choice, download and hardware test below and opens the studio in Advanced. Phone access is part of the advanced setup and of the settings.

1. Choose the interface language. The app keeps all twelve existing languages.
2. Optionally select an old Music Generator project directory to copy its library and songs. Import requires an empty library. The source database is opened read-only and backed up through SQLite, including committed WAL data; original songs are preserved. There is no library merge.
3. Review RAM/GPU information, language model recommendation and folders. A different model directory can be chosen, including an old installation's model folder. Existing model files must pass SHA-256 verification. A damaged existing final model is preserved: remove that damaged file manually or select a fresh folder, then retry.
4. The assistant recommends an ACE-Step language model based on memory. For example, an Apple Silicon Mac with 128 GiB gets 4B with Standard and can also download XL. Expert Mode lets you choose a different language model. The assistant includes the ACE-Step engine download when needed. To use another engine or set up the library first, choose **Continue without engines**, then open **Settings → Models → Engines**.
5. Download and run the hardware test. Downloads can be cancelled and resumed. The app does not activate incomplete or unverified files. If the accelerated language model fails its audio-code test, a separate CPU language-model process is tested and used.

The assistant suggests a ten-second trial when ACE-Step uses the CPU or when an installed engine cannot identify the synthesis device. A pending engine download alone does not trigger this advice. ACE-Step defaults to 90 seconds and supports 10–600 seconds in both modes.

To change the models folder after setup, open **Settings → Library & export**. The **Model folder** field switches the folder when the settings are saved; installed models stay in the previous folder and missing ones can be downloaded in model management. **Move models…** below the field takes the app-managed model files along instead. Its dialog lists how many of them the current folder holds and their size. Within a volume the files are renamed; across volumes they are copied with their modification time, and the originals are removed only after the new folder is saved. Saved checksum results move with the files, so no model is hashed again. Files that already exist in the new folder are kept, and their originals stay in the old folder. Partial downloads and files the app does not manage stay in place; subfolders the move leaves empty are removed. A failed or cancelled move restores every file. Like a plain switch, a move waits for queued songs and running model downloads. Neither path repeats the starter download of the setup assistant.

The first setup needs several GB and internet access. Model URLs, immutable revisions and SHA-256 checksums are in `models/manifest.json`. Generation, recording, analysis and playback are local after setup. Stable macOS builds check GitHub for application updates in the background.

The assistant saves its completion status in SQLite only after folder access and, in the advanced setup, downloads, integrity checks and the hardware test have succeeded. Later launches use that saved result and open the studio directly, without a model scan or waiting for the engine. Existing completed installations use this behavior without repeating setup. The engine starts when generation or analysis needs it; pending jobs also resume in the background. Models are checked at that point, using their saved checksum results where possible. Missing or invalid models report an error directing you to model management; the library remains accessible. Repeat setup and hardware testing explicitly through Settings → Models → Music generation → Hardware test in setup wizard….

When choosing a different song folder, the assistant explains that existing songs will be moved to the new location. When repeating setup with a different song folder, the app keeps the existing folder and settings until the hardware test succeeds and the new folder is authorized for playback. Cancelling or failing that validation leaves the existing library playable.

Settings → Models → Text & images → Language model runs on offers Automatic and CPU only. The choice is saved in SQLite and survives setup, restarts and bundle replacement. CPU only keeps synthesis on the accelerated engine and starts a separate CPU language-model process; Automatic still respects a CPU fallback detected by the hardware test. Changes take effect at the next generation/analysis without an app restart. The CPU process receives `--device CPU`; the engines ignore `GGML_BACKEND`. Engine readiness allows up to two minutes, with cancellation and process supervision intact.

Setup now keeps its measured backend result visible until **Go to studio** is selected. The Studio's compute-backend details distinguish language-model and synthesis execution, using only the current processes' model-execution logs. An idle server is not a confirmed GPU backend. See [backend evidence, pinned Windows CUDA architectures and the outstanding Pascal acceptance](backend-status.md) for details.

Settings → General → App settings → Expert Mode is off by default, including for old configurations without the setting. The Creator model drop-down offers only hardware-recommended Standard and, when its largest stage fits RAM and graphics memory, XL; the language model is assigned automatically. Click **Apply Expert Mode** to unlock other families, quantizations and manual language sizes immediately. Other families and quantizations also require Expert Mode for new backend work. Turning it off preserves any advanced selection and asks you to enable it again or explicitly adopt a recommendation. Already accepted jobs finish; playback and exports remain available. See [ModelPicker](model-picker.md#simple-selection-and-expert-mode).

Settings → Library & export → Export selects lossless WAV or MP3 at 192 kbit/s for both individual songs and ZIPs. Playback and the library keep their original audio. MP3 uses the bundled `mp3-codec` through the same owned-process supervisor. The parent copies source audio into temporary container storage before conversion; no external folder grants are needed by the converter. Converted copies are cached by source size/modification time and deleted with their song. Incomplete conversions never replace originals or existing export destinations. If conversion fails, choose WAV and inspect `logs/export.log`. The native save dialog uses the selected extension. All twelve languages include the upstream labels and conversion errors, with desktop-specific device-change instructions. [Temporary-file lifetime and startup recovery](export-cleanup.md) are documented separately.

On macOS, ZIP exports use Foundation's temporary item replacement directory so the save dialog's grant to the chosen file is sufficient. An existing ZIP is replaced only after the new archive is complete; no permission to create sibling files in the destination folder is required.

Newly generated audio carries the song's recorded music model, variant, known output terms and source links in its comment tag. The app records unresolved terms explicitly and flags reference recordings whose rights need to be checked. The same recorded terms are available to the song's usage display and survive later model changes.

| Download format | Model and usage metadata |
| --- | --- |
| WAV | RIFF INFO comment (`ICMT`) |
| MP3 | ID3v2 comment (`COMM`) at all three MP3 presets |
| Ogg/Opus | Vorbis `COMMENT` |
| AAC (ADTS) | The app's AAC export omits these tags |
| Without conversion | Copies the file with its existing tags. Older or imported files may lack them. |

The desktop and phone download menus show the format's metadata support. ZIP exports use the same behavior for each included audio file. To inspect a copied or extracted file independently, run `ffprobe -v error -show_entries format_tags=comment:stream_tags=comment -of json song.wav`. The format may report the comment as a file tag or a stream tag.

ACE-Step shows **IT** for synthesis iterations and **VAR** for language-model variance/temperature. New forms start at 80 and 0.85; saved songs retain their previous values. More iterations take longer; higher variance gives freer output, lower variance follows the style and prompt more closely. Use the explicit ModelPicker recommendation for other families, such as Turbo.

## Settings and export destinations

The gear opens **Settings** on the first click and shows a loading state while reading preferences. On macOS, the main window also accepts that click when the app was inactive. Loading failures offer a retry in the dialog.

The language-model device choice (**Automatic / CPU only**) is saved immediately, independently of other draft fields. It applies to the next generation or analysis and remains saved after **Cancel**. Other settings still require **Save**. If a device change fails, including while generation or analysis holds the engine, the previous choice remains selected and a localized message invites retrying. Accepted work is never interrupted by changing this preference.

Audio, lyrics and ZIP save dialogs share the last confirmed export directory across app restarts. With no usable saved directory, they start in the operating system's Downloads directory, falling back to the home directory if Downloads cannot be resolved. Cancelling a save dialog leaves the preference unchanged; a confirmed location is remembered even if exporting fails. This separate SQLite preference (`last_export_dir`) neither changes the library location nor controls import/model-folder dialogs. Remembering a path grants no persistent folder access; macOS authorizes each export through its native save panel.

## Windows startup error in 0.1.2

The published Windows 0.1.2 ZIP can stop at the splash with `state not managed for field startup` on `startup_status` ([issue #60](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/60)). Tauri created the configured windows before the setup hook registered `Startup`. [PR #49](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/49) disables automatic window creation and registers the state before building either window.

**Update to [v0.1.3](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.1.3) or newer.** The v0.1.3 pre-release, published on 1 November 2026, includes the fix at commit `80db782b291d29e0fb46dec0297561abd55ac3f9`. Its [release workflow](https://github.com/rabbitfiremediacreation/music-generator-desktop/actions/runs/41328062179) passed, including Windows package verification and upload. Download the [portable Windows ZIP](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/v0.1.3/Music-Generator-0.1.3-windows-x64.zip) or [Windows MSI](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/v0.1.3/Music-Generator-0.1.3-windows-x64.msi). Close the old app, then extract the complete ZIP into a separate folder or run the MSI. Start the new copy; downloading or launching the old 0.1.2 ZIP again does not include the fix. Models and songs remain in the user data folders described below.

For newer development revisions, Windows test packages are also available through CI:

1. Sign in to GitHub and open [Actions → Desktop bundles](https://github.com/rabbitfiremediacreation/music-generator-desktop/actions/workflows/desktop.yml).
2. Select a successful run for the desired `develop` commit. Maintainers can also choose **Run workflow** and a branch to build it. Pushes to `develop`, nightly runs and pull requests targeting `main` build macOS arm64, Windows x64 and Linux Vulkan; manual runs build Windows x64 and Linux Vulkan, and macOS arm64 only when `macos` is ticked. Only releases also build Linux CUDA.
3. Under **Artifacts**, download `Music-Generator-windows-x64`. Check the run's source commit; the artifact is a development build, not a published release. Artifacts require repository access and expire according to GitHub's retention policy.
4. Extract the outer artifact ZIP. For portable use, extract the `Music-Generator-VERSION-windows-x64.zip` inside it completely and launch its EXE. Keep its `engine` and `WebView2` folders together. Alternatively, install the included MSI after closing the existing app.

The [Windows test report in issue #60](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/60#issuecomment-6552584046) reports 80 successful starts out of 80 on revisions containing #49. This is contributor evidence on one machine. A black main window is tracked separately in [issue #53](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/53). CI's package checks exercise the relocated engine and installer; they do not certify GUI startup on the affected Windows/GPU systems. When checking a build, confirm that the Studio or setup window actually becomes visible, rather than relying only on a `ready` log line.

## Data and updates

Songs can be 10 seconds to 10 minutes long. Above five minutes the form shows a localized time/memory warning. The language model may occasionally return extra audio codes; the outgoing synthesis payload is capped at the requested duration × 5 and at 3000 codes (600 seconds). This does not rewrite saved song parameters. Synthesis failures inspect only new lines in the combined stdout/stderr engine log; memory exhaustion and the model's maximum-length error get specific explanations. Earlier jobs' memory errors are ignored. Ten-minute generation remains untested on 8 GiB machines; start with a short song on those systems.

New generations normalize to the actual audio peak instead of the engine's percentile clipping. Rust sends `peak_clip: 0` to both generation stages and reapplies it after LM enrichment. Existing library audio and stored parameters are retained. This addresses that normalization step; it is not a claim that every possible audible distortion has been eliminated.

- macOS: `~/Library/Containers/de.alphatester.music-generator/Data/Library/Application Support/de.alphatester.music-generator/`
- Windows: `%LOCALAPPDATA%\de.alphatester.music-generator\`. Apart from the Labs experiments with [OpenNativeEngines](ace-music-flash-vulkan.md) and [acemusic.cpp](ace-music-flash-acemusic-cpp.md) in Develop builds, ACE Music v1 Flash is not available on Windows for now ([#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502)). A runtime that a test build installed is in `%LOCALAPPDATA%\mg-flash\`, because [Windows limits the length of paths](ace-music-flash.md#kurzer-ordner-unter-windows). Remove it under **Settings → Engines**.
- Linux: `$XDG_DATA_HOME/de.alphatester.music-generator/` (normally `~/.local/share/…`)

The database is `music.db`. Models and songs default to subdirectories there; their locations are selectable. Logs are in `logs/desktop.log`, `logs/ace-server.log`, and, in split mode, `logs/ace-lm.log`. Each ACE-Step start adds a line `[App] Starting engine on GPU:` or `on CPU:` with its switches to the engine log, so `--clamp-fp16` is visible there. Paths, such as the models folder, are left out. The line gives the requested device; the engine's `[Load]` lines name the backend it actually uses.

All `*.log` files in `logs/` share one size limit. At startup the app shortens the largest ones until the folder fits into 16 MiB. While it runs, it checks every 10 seconds and shortens them once the folder exceeds 32 MiB, so only what is written between two checks can go beyond that. A shortened log keeps its last whole lines and stays the same file, because running engines hold it open for appending. Test reports (`*-report.json`) count but are never shortened. A panic in the app's own code adds a line `ERROR Panic` with its place and message to `desktop.log`.

**Settings → Report a problem → Save logs** writes these files and the problem report into a ZIP file on the user's computer and sends nothing. Folder paths, user names in paths and access keys are hidden, but prompts and lyrics can remain, so the app asks the user to look through the file before sharing it.

Deleting a song only sets `songs.deleted_at`. Its files stay in place until the user deletes it permanently in the trash. On the app's own connection, `songs` is a temporary view without the trash that hides the table of the same name, so new queries leave deleted songs out on their own. SQLite refuses to write to it. Use `main.songs` for writing and for everything that looks after files, such as cleanup, import and moving the library. Otherwise files of deleted songs look unused. See `src-tauri/src/trash.rs`.

Before upgrading an existing database schema, the app saves a SQLite snapshot in `backups/music.db-v<schema>-<id>.sqlite3` under the data directory. The snapshot includes committed database changes from the WAL and covers library metadata and settings. Keep separate copies of songs and models as needed. Builds that check the schema version refuse to open a database newer than they support. Version 0.2.0 and earlier ignore this version marker. To go back to one of those releases, open a separate copy of the pre-upgrade library restored from its matching snapshot. Work saved after the snapshot stays in the upgraded library.

Packaged macOS builds enable Apple's App Sandbox. Network client/server entitlements permit model downloads, update checks and the internal loopback engine connection. Microphone, printing and user-selected file access are enabled separately. Only the [chord sheet](ace-music-flash.md#akkordblatt-labs) prints. The Sparkle installer can look up its two bundle-specific Mach services. Pick external model/song folders through Browse so macOS can authorize them. Security-scoped bookmarks restore those grants after restarting. The bundled engine supervisor inherits the app sandbox, receives a transferable bookmark for the model folder and loads the installed engine plug-in into its own process. Signed releases notarize each macOS engine ZIP before publishing it. On Apple Silicon the app also contains an XPC service for VST 3 effects. It runs outside the sandbox, and only its `vst3-host` process may load libraries with other signatures. The app itself keeps its entitlements. See [the host](../engines/vst3-host/README.md). Building it needs CMake and Ninja.

The Windows app has no sandbox. It starts `vst3-host\vst3-host.exe` next to the app for VST 3 effects, with the same rights as the app. The process ends with the app, also after a crash.

The current ad-hoc test signatures have no stable Developer ID identity. Replacing the app with a different test build can require selecting external folders again; model and song files remain intact. Folder grants survive restarting the same build, which has been tested. Stable releases retain the same Developer ID identity across updates.

To import an existing library, use **Import existing library** in an empty installation and select the directory containing `music.db` through the native folder dialog.

Import copies SQLite/WAL data and songs, keeping original song parameters and source files. It does not merge populated libraries or change the previous installation. Existing models can be reused after checksum verification; authorize external model/song folders again through the native Browse dialog when required. The new app cannot silently inherit another identifier's sandbox permissions. Legacy browser-project imports still use the same button.

The Creator view switches verified local recommendations through a drop-down. **Settings → Models → Music generation → Add model** opens the [ModelPicker](model-picker.md); with Expert Mode enabled it provides 52 ACE-Step synthesis weights and eight language weights, a RAM-budget filter and verified resumable downloads. New jobs retain a model snapshot; existing songs keep their saved values.

Install the first macOS release with Sparkle in Applications from its DMG. Select the channel of the installed package under **Settings → About the app**. Packages with Sparkle then check for and download signed updates for their own channel in the background and install them when the app quits. Use **Music Generator → Check for Updates** or **Settings → About the app → Check for updates** to check immediately. To switch channels, choose and save the new channel in Settings, then install the offered package. Windows, Linux and macOS packages without Sparkle also offer a package download. Daily (nightly) and Develop are published with update notes regardless of whether Apple notarization is configured. Models and the library live outside the application bundle. Settings → Models → Music generation handles regular model changes. Settings → Models → Music generation → Hardware test in setup wizard… repeats the full setup, including storage locations, model downloads and the function test; completing it activates a recommended Standard or XL starter profile. Changing the song folder copies files first and switches the saved path only after successful copying; queued/running songs must finish or be cancelled before moving.

Closing while work is pending asks for confirmation. Running jobs and pending jobs are resumed on the next start. Cancelling a song explicitly leaves it cancelled until Retry. A control-pipe supervisor terminates the owned engine when the GUI exits, including an unexpected GUI crash. Other programs/processes are never stopped based on a port number.

If an engine job exceeds its time limit, the app cancels that job and reports the phase and elapsed minutes. For long songs, raise Timeout in Settings (gear); the existing default remains 30 minutes per engine operation. The song-list summary gives this guidance in all twelve languages, including for older stored German/English timeout messages. Retry retains the song's saved generation parameters; updating the app does not change them or overwrite your timeout setting.

The creation-time display measures each attempt from queue claim to completion, excluding waiting behind earlier variants. An additive nullable `started_at` column stores the start; old completed songs retain their previous display using the existing creation timestamp. Retry and restart recovery record a fresh start when the job is claimed. Existing generation parameters and timestamps are preserved during migration. Import supports older unversioned libraries and supported versioned schemas without changing the original library.

## Rust architecture

`AppState` composes the database, runtime and engine manager. `runtime.rs` owns operation admission, cancellation, configured readiness and job progress behind private fields. Its owned operation permit clears transient state on return, error or task cancellation. Configuration blocks new queue entries; generation still allows more songs to be queued. Stopping an engine does not clear completed setup. `engine/manager.rs` owns resident processes and timing updates; health checks clone the client before awaiting network responses. `jobs.rs` owns the generation worker.

`configuration.rs` provides the shared setup/settings commit path. Commands supply native folder authorization and publish UI events; setup supplies downloaded and hardware-tested settings, while normal edits use a typed `SettingsPatch`. Both validate and authorize before copying songs, then save the complete settings in one SQLite transaction. `configuration/library_move.rs` owns copying and rollback, while the database supplies queries and persistence. Copy or commit failures remove only this attempt's new copies and preserve originals. Originals are removed only after the settings commit. This handles reported errors; it is not a crash-atomic transaction across SQLite and the filesystem.

Blocking configuration work owns its operation permit until completion, even if the awaiting task is aborted. Tests exercise this with a blocked SQLite writer, plus authorization failure, SQL rollback, task cancellation, scoped cancellation and stable readiness. No schema migration or frontend command-name changes are required.

## Build

Development needs Node.js 24+, stable Rust, and Tauri's native build prerequisites. End users do not need these tools.

```sh
npm ci
npm run engine:prepare
npm run dev
```

`npm run dev` builds the mobile assets, starts Vite on `127.0.0.1:1420` and opens the desktop app with React Fast Refresh. React and CSS edits appear in the running window. Reloading the frontend reuses the completed native startup state. Packaged production builds embed the frontend and need no development webserver. Restart development after changes to embedded mobile assets or native code. For production bundles:

```sh
npm run lint
npm run build
npm test
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
npm run bundle
```

`release/` contains the platform bundles, engine ZIPs, per-target engine manifests and their SHA-256 files. Windows produces both `Music-Generator-VERSION-windows-x64.zip` and `Music-Generator-VERSION-windows-x64.msi`. The Windows bundle configuration (`src-tauri/tauri.windows-bundle.conf.json`) is loaded explicitly after runtime preparation, so ordinary Rust tests and development builds do not require downloaded WebView2 files. It uses [Tauri’s standard WiX MSI installer](https://v2.tauri.app/distribute/windows-installer/), with app-local WebView2 resources and its bootstrapper disabled. The existing app startup selects that bundled runtime. `npm run bundle` verifies/prepares the engine first. The Rust release build also refuses missing, mismatched or modified engine resources, including the required MP3 codec and native title runtime. `npm run build` builds only the frontend.

The desktop app icons use the waveform and colors from `static/favicon.svg`, matching the studio header: beige bars (`#ddc8aa`) on an anthracite gradient (`#434445` to `#2b2c2c`). Generate them with `npm run tauri -- icon static/favicon.svg --output PATH`, then copy the five configured PNG/ICNS/ICO files into `src-tauri/icons/`.

The preparation script builds the pinned Mac/Linux engine source revisions and checks the pinned Windows archive hash. The Mac revision adds the small `engine-sandbox.mm` bookmark bridge; its patch and build-recipe hashes are recorded alongside runtime-file hashes. Mac CPU code targets portable Apple Silicon variants and uses relative library paths. The app, supervisor and engine are signed from the inside out with separate parent/child entitlements. Linux builds Vulkan and CPU variants; the CI image installs build dependencies, users do not. YuE2 is compiled with a static Vulkan backend on Windows and Linux. audio.cpp uses the pinned upstream library on Windows and is compiled from the same revision on Linux, because the upstream Linux library needs glibc 2.38. `prepare-vulkan.sh` installs the pinned Vulkan SDK in CI when one of these engines or a Labs engine has to be compiled. `prepare-flash-vulkan.mjs` and `prepare-acemusic-cpp.mjs` build the Labs engines from the commits in `models/flash-vulkan-runtime.json` and `models/acemusic-cpp-runtime.json`. Only packages of the develop stream include them, under `labs/`: both on Windows, acemusic.cpp also on Linux. Pull requests compile an engine when its recipe changes and never package it. Windows includes app-local Visual C++ runtime DLLs from the build tools' redistributable directory and a Fixed Version WebView2 runtime pinned in `models/webview2.json`. Updating that manifest requires downloading the official Microsoft CAB and verifying its checksum. Ship a new bundle to update the fixed browser runtime.

[Branches und Releases](branches-and-releases.md) describes how `develop`, `main`, releases and hotfixes work together. The `Desktop bundles` GitHub Actions workflow runs for pull requests targeting any branch. A new push to a pull request cancels its running build. One Linux `checks` job runs Rustfmt, the TypeScript check, ESLint, the frontend tests and the desktop-script tests first. Pull requests targeting `main`, which are releases and hotfixes, then test and build macOS ARM, Windows x64 and Linux Vulkan/CPU packages. All other pull requests only run the Rust tests and Clippy on Linux and produce no packages; a manual run on the branch builds them. The `rust` jobs run the frontend build, desktop-script tests, Rust tests and Clippy, on Windows also the VST 3 host tests, and on Linux and macOS the tests of `engines/training-kit`. The `build` jobs run next to them on their own runners and build and verify the packages, including the macOS DMG check. The `merge-gate` job passes only when the checks and every test and build the changes need passed, so it can serve as the single required status check. Tested packages and SHA-256 files are available as downloadable CI artifacts. Pull request builds use ad-hoc macOS signing without Apple signing or notarization secrets and do not publish release assets or run the Linux CUDA job.

Pushes to `develop` and the nightly run build macOS ARM, Windows and Linux Vulkan/CPU and publish them to the develop and daily update streams; these streams contain no Linux CUDA package. A push to `develop` skips the Rust tests and Clippy on macOS, where runners are scarce; the nightly run, manual runs with the `macos` input, releases and pull requests to `main` include them. The Windows and Linux packages are published once the tests of the run and both packages succeeded. `publish-stream-macos` adds the signed macOS package to the same release when it is ready, so a scarce macOS runner does not hold back the others. Only one push build runs at a time. A new push cancels it and builds the newest state; only a publication that has started always finishes. The update notes start from the last published Develop build, so the next build covers the changes of cancelled ones. The check for code changes starts from the last build with a macOS package, the one the Sparkle feed offers. A push without code changes since then is skipped; one after a build that lacks its macOS package builds every platform again. The nightly run needs `develop` as the repository's default branch, because GitHub runs schedules only there. Manual dispatch tests and packages Windows and Linux, and macOS ARM only with the `macos` input. Publishing a GitHub Release, including a pre-release, triggers the full native matrix: macOS ARM, Windows, Linux Vulkan/CPU and Linux CUDA/CPU. Pushing a tag alone does not start the full matrix. Each platform stores its tested CI artifacts, then automatically attaches its packages and SHA-256 files to the triggering release after the tests and bundle checks of all platforms pass, including the macOS DMG check. A release therefore has no downloads while builds are running or if a job fails. Manual builds only store CI artifacts. Linux uses a checksummed Vulkan SDK 1.4.309.0 for its shader compiler, since Ubuntu 22.04 does not provide `glslc` in its standard package archive.

Only the `rust` jobs use a Rust dependency cache, and only runs on `develop` save it; pull requests restore it, which keeps the caches within the repository's 10 GB limit. The packages compile without one: it would take about 2 GB and not finish a Develop build earlier, since the signed macOS package takes longest. There are no npm caches: `npm ci` takes as long with them, and every pull request would store its own copy. CI saves the prepared native runtime before packaging the app. The cache key includes the runner, target and build recipes. When a recipe changes, CI can restore an older cache for the same target. It checks the recipe, file inventory and SHA-256 checksums for ACE-Step, the title helper, YuE2, audio.cpp and PyTorch individually. For example, changing the title helper reuses a verified Linux CUDA engine and skips CUDA Toolkit setup. A changed CUDA pin or architecture list rebuilds that engine. Each app build still produces and verifies its release packages.

Verified runtime archives from successful desktop workflows are also available for exact cross-branch and cross-tag restores for 90 days. A cold cache or a cache predating component records requires a full native build. Windows partial restores require the same fixed WebView2 pin and preparation recipe.

After packaging, `node scripts/desktop/verify-bundle.mjs` checks the artifact checksum, extracts it into a different directory containing spaces, checks that generation engines are absent from the app, installs the matching verified ZIPs into a temporary directory and starts ACE-Step through the packaged supervisor in CPU mode. A tiny tensor-free GGUF fixture permits an HTTP health check without model downloads or inference. The test also checks shutdown when the supervisor control pipe closes, plus the Windows runtime files. macOS additionally checks signing entitlements and actual OS denial of unselected file reads/writes by the main app and a read by the inherited engine. It repeats those checks after copying the app from a read-only DMG and ejecting it (`--dmg`). Windows CI also runs `node scripts/desktop/verify-bundle.mjs --msi`: installs the MSI silently into a directory containing spaces, repeats the resource and engine checks on the installed files, starts the app under Redirection Guard and checks the single restart through the desktop (`scripts/desktop/test-redirection-guard.ps1`, only with `CI` set), uninstalls it and checks removal of the executable, engine and browser. Installer calls have a ten-minute limit and preserve flushed verbose logs under `test-results/windows-msi/`; CI uploads them as `Windows-MSI-diagnostics` even when verification fails. A Windows-only command-line regression test checks that paths containing spaces fail promptly for a missing MSI rather than hanging in an argument-error dialog. These checks do not generate music.

Release uploads require a `vVERSION` tag matching the versions in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`. The uploader validates the exact platform file set and checksums before uploading. Identical existing assets are skipped; conflicting contents fail the job without replacing any files. A retry fills only missing assets. Upload failures fail the platform job while its CI artifacts remain available for recovery. To recover an older release without rebuilding, download its verified platform artifact from the successful release run, confirm its source commit matches the tag, and run `node scripts/desktop/publish-release.mjs --repository rabbitfiremediacreation/music-generator-desktop --tag vVERSION --target PLATFORM --directory ARTIFACT_DIRECTORY` with GitHub CLI authenticated and matching application versions checked out. `PLATFORM` is `macos-arm64`, `windows-x64`, `linux-x64` or `linux-x64-cuda`. Each directory must contain only that platform's packages and SHA-256 files.

Both the latest-release API request and the allowed asset-download URL prefix use [rabbitfiremediacreation/music-generator-desktop](https://github.com/rabbitfiremediacreation/music-generator-desktop) for in-app update discovery.

### macOS release signing and updates

Stable macOS releases require the GitHub Actions secrets `APPLE_CERTIFICATE` (base64-encoded Developer ID Application certificate and private key exported as a P12), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY` (the full Developer ID Application identity), `APPLE_ID`, `APPLE_PASSWORD` (an app-specific password) and `APPLE_TEAM_ID`. Daily and Develop use Developer ID signing when the first three are configured and ad-hoc signing otherwise. With all six configured, the bundle script notarizes and staples the app before creating the release ZIP, and also signs, notarizes and staples the DMG.

Generate a project-specific Sparkle key with the official Sparkle distribution's `bin/generate_keys --account music-generator-desktop`. Set the printed public key as the GitHub Actions variable `SPARKLE_PUBLIC_KEY`. Export the secret with `bin/generate_keys --account music-generator-desktop -x PATH` and store the file contents as the Actions secret `SPARKLE_PRIVATE_KEY`. Keep a secure backup of the same key for future releases. The private key must stay out of source control.

Publish Stable as **Latest** with a new numeric `vMAJOR.MINOR.PATCH` tag. The verified macOS job with Sparkle attaches its archive followed by the signed `appcast-macos-arm64.xml` and its checksum. Daily and Develop include Sparkle when its signing keys are configured, independently of Apple notarization. These packages use the workflow run number as `CFBundleVersion`, so Sparkle recognizes new builds even when the display version stays the same. After the macOS package of a Sparkle-enabled preview release is attached completely, CI replaces the feed on `desktop-feed-daily` or `desktop-feed-develop` together with the branch's `build.txt`, which records the active run number. It never returns to an older build. The feed points to the immutable ZIP on that channel's release tag.

Each preview channel keeps its two newest published releases and the release referenced by its Sparkle feed, which is older when newer builds lack their macOS package. CI removes the remaining published prereleases and their tags from that channel.

CI generates update notes from the changes since the previous published release on the same channel, or the previous Stable release for a new preview channel. The notes link merged PR titles, direct commit subjects and related GitHub issues. They appear in GitHub Releases. The notes in a signed preview feed start from the build that the feed offered before, so Macs miss no changes of builds without a macOS package. For Stable, CI appends a generated section and preserves the release author's text.

Smoke-test each channel with two consecutive notarized builds signed with the same Developer ID and Sparkle keys. Install the older build from the DMG into Applications, then verify background installation on quit and the newer build on the next launch. Use a separate run to verify **Check for updates** and relaunch. For a preview channel, use two builds with the same display version to verify that the workflow run number drives the update.

### Final Intel feed

0.4.1 is the final Intel release. Its installations read `releases/latest/download/appcast-macos-x64.xml`, so every Stable release also attaches the unchanged, Sparkle-signed 0.4.1 Intel feed from `scripts/desktop/intel-feed/` with its checksum. It offers only `Music-Generator-0.4.1-macos-x64.zip` from the `v0.4.1` release, so Intel Macs report 0.4.1 as current and are never offered an Apple Silicon package. Keep the `v0.4.1` release and its Intel assets. The Apple Silicon publish job attaches the feed, so until it has finished, and if a new Stable release fails before it, Intel Macs show Sparkle's update error when checking by hand; automatic checks fail silently. A retry of that job, also run by hand, attaches it. `publish-release.mjs` rejects a modified copy, because editing the file would invalidate its signature. Preview feeds no longer contain an Intel feed. The in-app check of older Intel builds looks for a `macos-x64.zip` asset and finds no update.

## LoRA catalog maintenance

**LoRA catalog review** runs Mondays at 04:41 UTC and can also be started from the Actions tab. Manual runs generate an artifact by default. Select **publish** on `develop` to open or update the same draft review PR. The scheduled run publishes the draft when it finds actionable changes. GitHub's **Allow GitHub Actions to create and approve pull requests** setting must allow the draft to be opened using the workflow token. The review artifact remains available if PR creation fails.

The check compares the pinned files and current Hugging Face metadata, and looks for standard PEFT candidates for known bases. It reads file metadata and small configuration files. A draft changes `docs/lora-catalog-review.md` for review. Update the bundled `models/lora-catalog.json` after checking the proposed revisions, compatibility, and license evidence.

Run the same read-only check locally with `node scripts/desktop/lora-catalog/check.mjs /tmp/lora-catalog-review.md`.

## Linux build variants

The Vulkan/CPU and CUDA/CPU AppImages each use a matching ACE-Step download. The CUDA engine ZIP includes the pinned CUDA Runtime and cuBLAS/cuBLASLt libraries. This build targets SM 61, 75, 80, 86, 89, 90 and 120a and requires NVIDIA driver 570.124.06 or newer for CUDA. Choose the Vulkan/CPU image for other GPUs. CPU execution is available in both variants. [NVIDIA release notes](https://docs.nvidia.com/cuda/archive/12.8.1/cuda-toolkit-release-notes/index.html)

Build and verify natively on Linux x64:

```sh
MUSIC_GENERATOR_LINUX_BACKEND=vulkan npm run bundle
MUSIC_GENERATOR_LINUX_BACKEND=vulkan node scripts/desktop/verify-bundle.mjs
MUSIC_GENERATOR_LINUX_BACKEND=cuda npm run bundle
MUSIC_GENERATOR_LINUX_BACKEND=cuda node scripts/desktop/verify-bundle.mjs
```

The CUDA compiler is installed only in `.cache/desktop/cuda/` from official component archives with pinned SHA-256 checksums. No NVIDIA driver is installed. Build targets, runtime provenance and CI cache keys separate the variants; switching the environment variable rebuilds incompatible resources. The app embeds its build variant so update checks keep the installed backend.

Both CI jobs run on Ubuntu 22.04 without an NVIDIA GPU. Before packing and again after relocated extraction, package checks reject missing ELF dependencies, absolute build-machine search paths, CUDA libraries resolved outside the package and bundled NVIDIA driver/stub files. They also check variant-specific backend libraries and run the CPU supervisor/engine health and MP3/title-helper tests without a system CUDA Toolkit in the loader path. CUDA virtual-memory management is disabled to avoid a startup link dependency on `libcuda.so.1`; CUDA Runtime loads the installed driver when using a GPU. Real CUDA generation, GPU memory limits and the supported SM targets still require acceptance on NVIDIA hardware; a successful CPU CI run does not certify GPU inference.

HeartMuLa has been removed from the application, model catalog, setup, runtime packages and build pipeline. Existing audio and downloaded model files are not deleted. A saved retired-provider selection restores an ACE-Step profile in memory and returns to the setup assistant; it does not rewrite old song parameters.

## Release acceptance

Automated tests cover serial queue behavior, stable seeds/variants, cancellation against late results, retry/restart, folders/favorites, lookup beyond 500 visible rows, imports with WAL and import rollback, path validation, HTTP-Range continuation/restart, checksum rejection, disk-space rejection, engine JSON/multipart results, timeout/cancellation and supervisor shutdown.

Before calling a platform release supported, test the actual bundle on a clean system without development tools: setup, at least one real generated song, file analysis, microphone permission/recording, waveform playback, WAV/TXT/ZIP exports, keyboard and screenreader operation, close during a job, reopen, offline operation and moving/replacing the program bundle. Linux needs additional current Ubuntu and Arch smoke tests. Windows needs a test with no preinstalled WebView2/VC++ runtime. CI compilation alone is not equivalent to these checks.

### Library import and song-storage assistant

The setup action **Import existing library** opens a three-step assistant: select the old installation, confirm song storage, and review before copying. Both the old web project's root (`data/music.db`) and the data folder itself (`music.db`) work. Selecting only `songs` explains the problem and offers a new native selection of its parent. The app never searches an unselected parent directory. The song destination shown in the assistant takes effect immediately, even before model setup completes. Model locations are not changed by the import.

The preview reports song/folder counts, audio bytes, free space, collisions and access problems. A separately configured old song folder can be located or authorized directly. Missing files require explicit partial-import consent: their titles, lyrics, parameters, favorites and folder assignments remain, with an **Audio file missing** label. They cannot play or export audio, do not count as available audio, and do not block later moves. Lyrics remain exportable. Import still requires an empty library; merging and relinking missing files are not supported.

The source is opened read-only and backed up through SQLite, including committed WAL data. Only the snapshot is migrated. Files are created exclusively, without overwriting existing destination files. Copy failure, database failure and cancellation remove only files created by this attempt. The database records songs, folders and their destination in one transaction. **Change song storage** in settings uses the same destination checks and the existing move transaction: keep old files until the new location is committed, then remove them. Finish or cancel queued/active generations before moving.

On macOS, a stored path does not confer access outside the app container. Select the source installation, any separate old song folder, and an external destination through native dialogs. Source access is needed only for the current import. Destination access is persisted with an app-scoped security-scoped bookmark and restored on startup; a revoked or invalid grant requires selecting the folder again. Existing `user-selected.read-write` and `bookmarks.app-scope` entitlements suffice. No Full Disk Access or blanket directory entitlement is needed. Playback also receives a Tauri asset-protocol grant for the committed destination. See [Apple's sandbox file-access documentation](https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox).


## Pfadeingabe und Startordner der Dateidialoge (#20)

Im Einrichtungsassistenten lassen sich Modell- und Songordner direkt bearbeiten. Beide benötigen absolute Pfade; äußere Leerzeichen werden entfernt. Leere oder relative Pfade und `~/…` werden nicht übernommen. Neue Ordner sind zulässig und werden erst beim Start der Einrichtung angelegt. Die Schätzung prüft beide Ziele nach 300 ms Eingabepause; überholte Antworten werden verworfen. Eine Datei als Ordner oder fehlender Zugriff ergibt einen übersetzten Hinweis. Fehler speichern keine neuen Einstellungen. Modellpfade werden weiterhin im Einrichtungsassistenten geändert.

Alle nativen Datei- und Ordnerdialoge verwenden diese Regeln:

| Zweck | Vorrangiger Startordner | Eigene Erinnerung | Erster Start |
| --- | --- | --- | --- |
| Modelle | Aktueller Modellpfad | Modellordner | Benutzerverzeichnis |
| Songziel (Einrichtung, Einstellungen, Import und Verschieben) | Aktueller Zielpfad | Gemeinsamer Songzielordner | Benutzerverzeichnis |
| Bisherige Installation | Aktuelle Importquelle bzw. vorgeschlagener Projektordner | Installationsquelle | Benutzerverzeichnis |
| Bisheriger Songordner | Aktuelle bzw. erkannte Audioquelle | Bisheriger Songordner | Benutzerverzeichnis |
| Audioanalyse | Zuletzt ausgewählter Audioordner | Audioimport | Benutzerverzeichnis |
| Audioexport (WAV/MP3), Lyrics als TXT und ZIP | Zuletzt bestätigter Exportordner | Gemeinsamer Exportordner (`last_export_dir` in SQLite) | Downloads |

Fehlt der aktuelle Pfad, folgt der zuletzt bestätigte Ordner dieses Zwecks, danach der Standard aus der Tabelle. Ordner- und Audioimport-Erinnerungen werden lokal unter `dialog-folders:v1` gespeichert; die gemeinsame Export-Erinnerung liegt unabhängig davon in SQLite. Beide bleiben über Neustarts erhalten. Bei einem neuen eingegebenen Pfad startet die Auswahl im nächsten vorhandenen übergeordneten Ordner. Gelöschte Erinnerungsordner werden übersprungen; fehlt Downloads, gilt das Benutzerverzeichnis. Abbrechen verändert weder Formular noch Erinnerung. Beschädigter oder gesperrter Verlaufsspeicher verhindert die Auswahl nicht. Exporte behalten ihre lokalisierten Dialogtitel und Formate.

Den Dateinamen schlägt das Backend vor (`exports/names.rs`). Einzelexporte heißen nach dem Titel und dem Buchstaben der Version, etwa `Regenlied B.wav`, ohne Titel nach dem Anfang der Beschreibung. Das ZIP eines Bibliotheksordners heißt wie der Ordner, sonst `Music Generator.zip`. Unter Windows verbotene Zeichen werden zu `_`; Punkte, Leerzeichen und `_` am Rand entfallen. Ein Titel wird nach 80 Zeichen gekürzt, bei Schriften mit mehr als zwei Bytes pro Zeichen früher, der Buchstabe bleibt erhalten. Vor Gerätenamen wie `AUX` steht ein `_`. Dieselbe Regel gilt für Namen im ZIP, im [Mixer](stem-separation.md) und beim Download auf dem Handy.

Auf macOS sind diese Pfade nur Vorschläge, keine Zugriffsberechtigungen. Ein externer Ordner muss bei Bedarf über **Auswählen…** freigegeben werden. Zielordner erhalten weiterhin persistente Sandbox-Bookmarks; Importquellen und zur Analyse ausgewählte Audiodateien benötigen nur die aktuelle Sitzungsfreigabe. Ein verlorener Bookmark erfordert erneute native Auswahl.

Klick, Enter und Leertaste auf das Upload-Logo öffnen einen nativen Audio-Dateidialog für WAV, MP3, FLAC, M4A, OGG und AIFF (`.aif`, `.aiff`). Rust liest ausschließlich dessen bestätigte Datei und begrenzt sie auf 60 MiB, bevor sie denselben Analyseablauf wie Drag-and-drop und Mikrofonaufnahmen durchläuft.

ace-server liest nur WAV und MP3. Diese Dateien gehen unverändert an die Engine. FLAC, M4A (AAC-LC oder ALAC), Ogg Vorbis und AIFF wandelt Rust vorher im Speicher in ein WAV mit 16 Bit, ohne externe Programme und ohne temporäre Dateien. Abtastrate sowie Mono oder Stereo bleiben erhalten, bei mehr Kanälen zählen wie in der Engine nur die ersten beiden. Das dekodierte Audio darf höchstens 128 MiB belegen, das sind gut elf Minuten Stereo bei 48 kHz. Über die Ablehnung entscheidet der Codec und nicht die Dateiendung: Opus, AC-3 oder AAC-ELD lehnt die App ab, bevor die Engine startet. Bei AIFF liest sie unkomprimiertes PCM, auch als AIFC mit `sowt`. Komprimiertes AIFC wie IMA 4:1 lehnt sie ab.

AIFF gilt nur für die Analyse und steht deshalb in `ANALYSIS_EXTENSIONS` statt in `AUDIO_EXTENSIONS`. Spurtrennung, LoRA-Training und eigene Mastering-Kurven nehmen es nicht an.

## Windows window placement (#89)

The tester reported 31 physical pixels of height growth per normal relaunch on
Windows 10 with a GTX 1060, one monitor and 100% scaling. The installed build
`2c9daeb8` reproduced it from a saved 1200 × 800 client size. Main
`f1a1af708fb64bf239439169c538a5ae958eae2c` and PR #83
`ed37f502fe60855f388208d50f1bbd004fecff74` had the same startup window
creation and native presentation recovery code when compared for this fix.

The window-state plugin saves physical client dimensions and previously replayed
them through a post-creation inner resize. Windows must translate that resize
into outer bounds for the undecorated, shadowed frame. The fix moves the hidden
window to the target monitor, recalculates its frame, measures its actual
non-client extents, then sets the outer bounds in physical pixels. The plugin
continues saving state at close. The exact source of the reported 31-pixel
offset still needs a native trace.

For native acceptance, save a normal window that fits on the monitor and close
the app. Run `scripts/desktop/test-window-relaunch.ps1 -Executable <exe>` in
PowerShell. Repeat with a maximized window and on a secondary monitor at a
different scale. For a disconnected monitor or an oversized legacy state,
first verify that the window opens on an available work area, then close it
and run the five-launch check against the repaired state. Record Windows
version, build commit, monitor layout, scale and measured bounds in
[issue #89](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/89).

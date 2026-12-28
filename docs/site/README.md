# Music Generator documentation

This independent Astro/Starlight project publishes the German and English desktop documentation. It has its own dependencies and lockfile. It builds separately from the root Vite/Tauri desktop application.

Scope agreed in [issue #6](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/6#issuecomment-6398632531): German and English, followed by text and screenshots from real installations in pull requests. The app's twelve interface languages do not imply twelve documentation languages.

## Local preview and validation

Use Node.js 24 or newer. From the repository root:

```sh
npm --prefix docs/site ci
npm --prefix docs/site run dev
```

Open `http://localhost:4321/music-generator-desktop/de/` or `http://localhost:4321/music-generator-desktop/en/`.

Before submitting a pull request:

```sh
npm --prefix docs/site run check
npm --prefix docs/site run build
npm --prefix docs/site run preview
```

Preview the production output at the same paths. Check both languages, the language selector, sidebar, search, edit links and narrow-screen layout. The generated site is in `docs/site/dist/`; never commit it or `node_modules/` or `.astro/`.

## Add or edit a page

| Location | Purpose |
| --- | --- |
| `src/content/docs/de/index.md` | German landing-page metadata |
| `src/content/docs/en/index.md` | English landing-page metadata |
| `src/data/landing.ts` | German and English product-page copy |
| `src/data/tour.ts` | Sections of the product page in order, with text, links and clips |
| `src/data/{studioDemo,themes,conversation,engines,network}.ts` | Hero copy and tracks, theme palettes, MCP example, engine table and what works offline |
| `src/content/docs/{de,en}/releases/` | Release notes with showcase data in the `release` frontmatter |
| `src/data/releaseSchema.ts` | Fields of the `release` frontmatter |
| `src/data/releases.ts` | Verified release, platform requirements, download and checksum links |
| `src/components/ProductLanding.astro`, `src/components/landing/` | Order of the sections and one component per section |
| `src/scripts/studioDemo/` | Stem player, meter movement and the `<studio-demo>` element of the hero |
| `src/assets/studio/` | Mixer pictures, the positions of their controls and five stems of the demo song |
| `src/components/Downloads.astro` | Platform downloads and optional alternative packages |
| `src/data/videos.ts`, `src/components/VideoOverview.astro` | Video page: YouTube videos sorted into topics and tutorials, newest first |
| `src/components/ReleaseOverview.astro`, `ReleasePage.astro` | Release list and page for a single version |
| `src/scripts/auroraSky.ts` | Animated sky behind the page headers, drawn with slop3.js |
| `src/styles/landing.css`, `src/styles/landing/` | Shared product and release page styles, and one stylesheet per landing section |
| `src/styles/docs.css` | Matching documentation theme, including light mode |
| `src/content/docs/{de,en}/guides/` | Manual, one directory per sidebar group and matching filenames in both languages |
| `src/assets/screenshots/` | Screenshots, processed by Astro, with provenance notes; the manual uses `manual/{de,en}/` |
| `astro.config.mjs` | Site URL, language selection and navigation |

For example, add `guides/music/first-song.md` to both language directories. Use matching paths so the language selector stays on the same topic. Start each Markdown file with:

```yaml
---
title: First song
description: Create your first song with Music Generator Desktop.
sidebar:
  order: 1
---
```

Translate the title, description, prose and image descriptions. Keep one task per page and use the exact labels of the app in that language. The sidebar lists every file in an existing group automatically; only a new group needs an entry in `astro.config.mjs`. Also link the page from `guides/index.md`. Starlight uses German as the fallback if a translation is still pending; say so in the PR and complete the English counterpart as a follow-up.

Use relative links between pages, including a trailing slash: from a landing page, `./guides/installation/`; from one guide to another in the same group, `../first-song/`, and in another group, `../../stems/mixer/`. Do not link to Markdown source files for navigation. Relative links preserve the language and the GitHub Pages `/music-generator-desktop/` base path.

Each guide page has an **Edit page / Seite bearbeiten** link to its source on `main`. You can use GitHub's editor to propose a pull request. Existing technical references under `docs/` remain outside this site; link to them on GitHub when needed.

The two landing pages use `template: splash`; `PageFrame.astro` renders the custom product page at the two language home URLs and the release layout for `releases/`. Other routes, including 404 pages, retain Starlight's page frame. Edit the bilingual product text in `src/data/landing.ts`. Regular guide pages keep Starlight navigation, search, language selection and Markdown editing. The release branch updates `src/data/releases.ts` for the download section. Publish the site only after checking that every package and `.sha256` URL exists in the published release; missing editions must not receive guessed URLs.

The Observer greets visitors on the German and English home pages. The components in `src/components/observer/` connect the current section and audio player to the shared scene in `../../frontend/observer/`. The artwork lives in `../../assets/observer/`. Its `site/` subdirectory holds the concept book, web posters, fonts, theme illustrations and moth. The footer links to `observer-licenses.txt`, assembled from the original license files when Astro builds the site. See [the artwork license](../../licenses/Observer.txt) before distributing these files.

The renderer loads after the page is ready. Reduced motion, unsupported WebGL 2 and devices with limited resources keep the poster. Run `npx vitest run --root . docs/site/src/components/observer` from the repository root to test chapter transitions.

Create, Remix and Mix use short silent clips that play while they are on screen. Each clip has a pause button, and reduced motion keeps it on its poster until someone presses play. Without JavaScript, the native video controls remain. The theme picker works with CSS only.

### Songs on the home page

`src/assets/songs/` holds the songs of the jukebox, listed in `src/data/demoSongs.ts`. They were made in December 2026 in a development build of 0.5.0 with ACE Music v1 Flash and the experimental engine Native MLX, and mastered in the app. Each file is the master as AAC with 128 kbit/s, lowered by 1.5 dB so that the compression does not clip. A song appears on the pages named in `locales` and loads only after someone presses play.

`src/assets/mastering/` holds 24 seconds of one song per language before and after mastering. Both files are matched to the same loudness, and `waves.json` holds their peaks for the picture. Replace all of them together.

### Demo song

`src/assets/studio/` holds a real song, generated on 18 December 2026 on a Mac with an M5 Pro (64 GB) in the app, version 0.4.0, over MCP:

- “Immer für euch da”, YuE2 3B (`YuE2-3B-BF16.gguf`), 54 seconds, seed 1803546410, chosen by ear from seven versions. The run took 77 seconds including model loading.
- Style: `German trip hop, lo-fi hip hop, vocals enter right away, smoky intimate female lead vocal singing in German, clear close-up diction, dusty vinyl crackle, slow swinging boom bap breakbeat with crisp snare, deep warm electric bass, mellow Rhodes electric piano chords, clean jazzy electric guitar licks, late-night city mood, hypnotic and warm, 86 bpm`
- Lyrics, with `[Verse 1]`, `[Chorus]` and `[Outro]` before the three parts: `Music Generator, alles offline / Keine Abogebühren / Du entscheidest, was du möchtest / und wie viel`, `Abonniere uns auf YouTube / und gib dem Repo einen Star / Music Generator / ist immer für euch da`, `Music Generator / ist immer für euch da`
- Separated in the app with MVSep Mega 53 into `vocal`, `bass`, `guitar`, `keys` and the reconstruction difference in 33 seconds. The drums are that difference, because the model finds little of this breakbeat beyond the kick. All five tracks add up to the original.
- A common gain, a 1.5-second fade-out and AAC encoding at 96 kbit/s are the only processing.
- The YuE2 weights are licensed under CC BY-NC 4.0. Check their terms before using the song elsewhere.

The mixer pictures show the same stems in the v0.4.0 interface at 1640 × 1000 points. The vocal and difference tracks were renamed to Gesang/Vocals and Schlagzeug/Drums in the app, the "unsaved mix" note is hidden, and the lit picture has all tracks muted and all meters forced to full. When the song or the pictures change, replace the stems, all four pictures, `layout.json` and the copy in `src/data/studioDemo.ts` together.

### Captures

The stills in `docs/screenshots/fairydust/` were taken on 29 November 2026 from the v0.3.0 React frontend (commit `2ecb583`) in Chromium, German UI, with fixture IPC responses, a local sample library and synthesized test audio for the mixer. The clips in `docs/screenshots/fairydust/clips/` and the theme pictures in `src/assets/themes/` were recorded on 18 December 2026 from the `v0.3.0` tag in the same way. Their generation progress is simulated and sped up, and the mixer plays the stems of “Rooftop Season”, an earlier demo song made with ACE-Step. Each `.webp` is the poster for the `.mp4` of the same name.

## Add release notes

Add `releases/<major>-<minor>-<patch>.md` in both languages with `template: splash` and the `release` fields from `src/data/releaseSchema.ts`. The overview and version links pick the page up automatically. Release notes are not part of the manual sidebar. Each highlight's `section` must match the ID of a heading on that page. Put the stories first and fold long lists and pull request links into `<details>`.

Keep `draft: true` until the version is published; drafts only appear in `astro dev`. For the release, add `date`, `downloadUrl` and `compareUrl`, remove `draft`, and update `version` and `notesVersion` in `src/data/releases.ts`. A patch gets a section at the top of its feature release page instead of a page of its own: update that page's `downloadUrl` and only `version` in `src/data/releases.ts`. Notes for 0.2.0 and 0.3.0 used to live under `guides/`; `astro.config.mjs` redirects those URLs.

The sky uses [slop3.js](https://github.com/frankhildebrandt/slop3.js), installed from GitHub and pinned to a commit in `package.json`. It stops when off-screen, shows a still frame with reduced motion and leaves the CSS background when WebGL 2 is missing.

## Add a video

Add it to `topicVideos` or `tutorialVideos` in `src/data/videos.ts` and name the version it shows. Topics also need the video's thumbnail as WebP, 960 pixels wide, in `src/assets/videos/`. The page links to YouTube and loads nothing from there. If a video covers a release, set `videoUrl` in both release pages.

## Add real installation screenshots

Put PNG, JPEG or WebP files in `src/assets/screenshots/`, with descriptive names such as `windows-0.1.2-smartscreen-de.png`. From a manual page such as `de/guides/installation/windows.md`, embed an image using:

```md
![Describe the visible step in the page's language.](../../../../../assets/screenshots/windows-0.1.2-smartscreen-de.png)
```

Add the file only when you have the real screenshot; this example filename is not a bundled asset. Record the app version, OS version, hardware, UI language, capture date and the step shown in `src/assets/screenshots/README.md`. Include a translated caption when sharing an image across languages. Remove private paths or personal data before committing. Do not present existing development/PR images as evidence of a fresh installation. M1, Intel, Windows and M4 Mini walkthroughs can be added independently.

## Sources and versions

The manual and latest published release notes cover **v0.5.2 CyberTek**. Manual pages for features of the next version carry `draft: true` and a version badge, so they only appear in `astro dev`. When that version is published, remove both, link the pages from `guides/index.md` and update version numbers, package names and tagged links in `guides/`. The release event builds eight desktop packages across five platform targets as well as engine packages and checksum files. Before publishing the site with new direct download links, compare the published package filenames and their SHA-256 digests with the uploaded checksum files. Develop and Daily preview lists use channel searches because individual preview tags expire.

Keep the release links on the installation pages current when updating download examples. Verify the actual release and asset filenames; a version in `main` or `develop` alone does not prove that a download contains a feature. Use tagged source links for release-specific instructions. Historical `0.2.6` and `0.2.7` claims from the old desktop prose were not adopted: they did not match the desktop version, and the original feature introduction versions were not established. Do not assign a new introduction version without evidence.

Keep later hardware timings, download sizes and acceptance results tied to their exact version, model and computer. Do not turn an individual test result into a general performance promise.

## GitHub Pages

The separate `.github/workflows/docs.yml` validates documentation pull requests. Only a manual run on `main` deploys to the `github-pages` environment: `gh workflow run docs.yml --ref main`. A merge alone publishes nothing, because a release reaches `main` hours before its downloads exist. PR runs do not deploy or configure Pages. Only the deployment job receives Pages write and OIDC permissions. No desktop engine, Rust build or application release is needed to build this site.

A repository maintainer must select **Settings → Pages → Build and deployment → Source: GitHub Actions** once and allow the `github-pages` environment to deploy from `main`. The published address is `https://rabbitfiremediacreation.github.io/music-generator-desktop/`, with German at `de/` and English at `en/`. This scaffold does not change repository settings or publish from the local checkout.

Framework references: [Starlight internationalization](https://starlight.astro.build/guides/i18n/), [Markdown authoring](https://starlight.astro.build/guides/authoring-content/) and [Astro on GitHub Pages](https://docs.astro.build/en/guides/deploy/github/).

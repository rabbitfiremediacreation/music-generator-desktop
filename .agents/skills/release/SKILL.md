---
name: release
description: Prepare and publish a new version of this repository from develop, through a release branch, main, the merge back into develop, the tag and the website. Use when the user wants to prepare, continue or publish a release such as 0.6.0. Not for patch fixes to the current Stable; use hotfix for those.
---

# Release a new version

A release takes the current `develop`, integrates `main`, gets its docs ready, and goes to `main` and back to `develop`. The tag comes last. [Branches und Releases](../../../docs/branches-and-releases.md) explains the model.

Three steps are visible to every user. Ask for an explicit go before each one: merging into `main`, publishing the GitHub release, publishing the website.

In the commands, `X.Y.0` is the new version.

## 1. Agree on the scope

- Show the user the open issues of the milestone, the open pull requests and the state of the last Dev build. A failed Dev build has to be fixed first.
- Agree on version, codename, planned date and what moves to the next milestone.

## 2. Create the release branch

```sh
git fetch origin --tags
git switch -c release/X.Y.0 origin/develop
git merge origin/main
git push -u origin release/X.Y.0
```

`main` is normally contained already, because every hotfix goes back to `develop`. If the merge brings changes, find out why that step was missed.

From here on, the branch only receives release work and fixes for this version, by pull request against `release/X.Y.0`. New features keep going to `develop`.

## 3. Prepare

- **Version:** `develop` normally carries `X.Y.0` already. Otherwise set it as described under [Set the version](#set-the-version).
- **README.md and docs/desktop.md:** status line, date, Stable download link, release notes link, headings that name the version.
- **Website:** follow "Sources and versions" and the release notes section in [docs/site/README.md](../../../docs/site/README.md): remove `draft: true` and the badges, complete the release pages in German and English, update `src/data/releases.ts`.
- **Notices:** `THIRD_PARTY_NOTICES.md` covers every engine and model added since the last release.
- **GitHub release text:** write it in English, in the form of the previous release (`gh release view --json body`): date, comparison link, what changed, downloads, known limits, transparency note. Keep it outside the repository.

Take every claim from code and pull requests. Say what has not been tested on real hardware.

## 4. Test and merge into main

- Open the pull request `release/X.Y.0` → `main` with the [pull-request](../pull-request/SKILL.md) skill. It builds and verifies every platform except Linux CUDA, which only the published release builds.
- Have the packages of that run tested: a fresh start, an update of a **copy** of a library from the last Stable, one generated song, one export.
- After the user's go, merge with a merge commit. Never squash.

## 5. Merge main back into develop

```sh
git fetch origin
git switch -c back-merge/X.Y.0 origin/develop
git merge --no-ff origin/main
```

- Merge `main`, not the release branch: the commit that gets the tag must be part of `develop`.
- Resolve conflicts so that `develop` keeps its newer code. If its version number is already higher, keep that too.
- After a release, set the next version in the same pull request, for example `0.7.0` after `0.6.0`. After a hotfix, `develop` keeps its version.
- Open the pull request against `develop` and merge it with a merge commit.

## 6. Tag and publish

Publishing the release creates the tag and starts the Stable builds. Pushing a tag alone builds nothing. Tag the merge commit on `main`, by its SHA:

```sh
git fetch origin
git rev-parse origin/main
gh release create vX.Y.0 --target MERGE_SHA --title "Music Generator X.Y.0 — CODENAME" --notes-file NOTES_FILE --latest
```

Before running it, check that this SHA is the reviewed merge commit and that its three version files say `X.Y.0`.

Then follow the run until `publish-release` has finished for all four targets and `publish-stable-notes` is done. A failed job is retried with `gh run rerun RUN_ID --failed`. If the code has to change, never move the tag: publish a hotfix.

## 7. Publish the website

- Check that every download link on the installation pages and in `src/data/releases.ts` exists as a release asset, with its checksum.
- After the user's go: `gh workflow run docs.yml --ref main`. Then open the published download page and release notes in both languages.

## 8. Finish

- Close the milestone and move what is left to the next one.
- Delete the merged `release/` and `back-merge/` branches and clean up as described in [AGENTS.md](../../../AGENTS.md).
- Report: release link, website, builds, what was tested, what was not.

## Set the version

Six files carry it: `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json` and the line `**Quellstand X.Y.Z**` in `README.md`.

```sh
npm version X.Y.Z --no-git-tag-version
```

This updates the two npm files. Edit `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and `README.md` by hand, then update and check the lock file:

```sh
cargo update --manifest-path src-tauri/Cargo.toml --workspace --offline
cargo metadata --manifest-path src-tauri/Cargo.toml --locked --format-version 1 > /dev/null
node --test scripts/desktop/release-version.test.mjs
git diff --stat
```

Only these six files may change, each only in the version of this app. The Stable version, date and links in `README.md` stay as they are until a release is prepared.

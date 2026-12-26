---
name: hotfix
description: Fix the current Stable version of this repository without shipping what is on develop, as a new patch version from main. Also ports single finished changes from develop to Stable, and corrects the published website. Use when the user asks for a hotfix, a patch release such as 0.5.2, or wants a change from develop in the current Stable.
---

# Hotfix the current Stable

A hotfix starts from `main`, contains as little as possible and goes to `main` and back to `develop`. [Branches und Releases](../../../docs/branches-and-releases.md) explains the model.

As with a release, ask for an explicit go before merging into `main`, before publishing the GitHub release and before publishing the website.

## 1. Confirm the need

- Reproduce the problem on `origin/main`, or show it in that code. Something that only exists on `develop` is fixed there with [implement](../implement/SKILL.md).
- Agree with the user on what goes in. Everything else waits for the next version.

```sh
git fetch origin --tags
git switch -c hotfix/X.Y.Z origin/main
```

`X.Y.Z` is the last Stable with its patch number raised by one.

## 2. Bring in the fix

**Already on `develop`:** port the merge commit of its pull request.

```sh
gh pr view NUMBER --json mergeCommit --jq .mergeCommit.oid
git cherry-pick -x -m 1 MERGE_SHA
```

`-x` records where the change came from. Port only this change: if a conflict pulls in other work from `develop`, rewrite the fix for `main` instead and say so in the pull request.

**Not fixed yet:** fix it here, with a test that fails without the fix. It reaches `develop` through the merge back.

**Never port a database migration.** Its position in `src-tauri/src/db/migrations.rs` is the schema version of the library. On `main` it would get a different number than on `develop`, and libraries would break when users update. If the fix needs a schema change, stop and discuss it with the user. Check with:

```sh
git diff --stat origin/main -- src-tauri/src/db
```

## 3. Prepare the patch version

- Set the version in all five files, see "Set the version" in the [release](../release/SKILL.md) skill.
- Update date, version and links in `README.md` and `docs/desktop.md`.
- Website: a patch gets a section at the top of its feature release page, in German and English. Update that page's `downloadUrl` and `version` in `src/data/releases.ts`, see [docs/site/README.md](../../../docs/site/README.md).

## 4. Merge, merge back, tag

Open the pull request against `main` with the [pull-request](../pull-request/SKILL.md) skill. All platforms build. Test the fix in the packages of that run, together with an update of a **copy** of a library from the last Stable.

Then follow steps 4 to 8 of the [release](../release/SKILL.md) skill, with these differences:

- In the merge back, `develop` keeps its own, higher version number. If the fix was ported, `develop` already has it: keep the version from `develop` when both conflict.
- If a `release/` branch is open, merge `main` into that branch as well.
- Close the milestone only if the patch has its own.

## Website corrections without a new version

Start from `main` as above, but name the branch `docs/TOPIC` and leave the version alone. After the merge, publish with `gh workflow run docs.yml --ref main` and merge `main` back into `develop`. There is no tag and no GitHub release.

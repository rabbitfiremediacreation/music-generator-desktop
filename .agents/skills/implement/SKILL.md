---
name: implement
description: Implement a feature, fix or other change for the next version of this repository, from a branch off develop to a pull request against develop. Use for any ordinary change to code or docs. Not for releases and not for fixes the current Stable needs right away; use release or hotfix for those.
---

# Implement a change

Changes for the next version start from `develop` and return to it. [Branches und Releases](../../../docs/branches-and-releases.md) explains the model.

## 1. Start from develop

- Read the issue and confirm in the code of `origin/develop` that the problem still exists.
- If it breaks the current Stable badly enough that users cannot wait for the next version, propose a hotfix and ask.
- Ask when the goal or a decision is unclear. Do not guess.

```sh
git fetch origin
git switch -c t3/ISSUE-TOPIC origin/develop
```

In a worktree that already has its own branch, make sure it is based on `origin/develop`, not `main`.

## 2. Implement

- `develop` must stay releasable. Put unfinished or experimental features behind a Labs switch.
- Append database migrations at the end of `MIGRATIONS` in `src-tauri/src/db/migrations.rs`. Never change or reorder one that is already on `develop`: Dev builds have run it on real libraries.
- Leave the version number alone. It changes only after a release or with a hotfix.
- Update the docs with the behavior. Website pages for the coming version carry `draft: true` and a version badge, see [docs/site/README.md](../../../docs/site/README.md).

## 3. Check locally

Run what your change touches. CI runs all of it on Linux.

```sh
npm run check && npm run lint && npm test
npm run test:desktop
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
```

## 4. Open the pull request

- Follow the [pull-request](../pull-request/SKILL.md) skill with `develop` as the base.
- Pull requests against `develop` build no packages and run the Rust tests on Linux only. A push to `develop` adds Windows, but not macOS. Start the tests and packages for Windows and Linux by hand when the change depends on Windows, touches an engine or packaging, or needs testing in the real app: `gh workflow run desktop.yml --ref BRANCH`.
- macOS runners are scarce. Add `-f macos=true` only when the change itself needs a Mac, such as code behind `cfg(target_os = "macos")`, an MLX engine or the macOS package. No other merge into `develop` waits for a macOS job.
- Merge only when the user asks, always with a merge commit.

## 5. After the merge

- The merge cancels the running Dev build and starts a new one with everything since the last published build. Only rerun the newest run: rerunning an older one cancels the newer. If the build fails because of your change, fix it right away or propose a revert: until then nobody gets new Dev builds.
- If the current Stable needs the fix too, port it with the [hotfix](../hotfix/SKILL.md) skill.
- Clean up as described in [AGENTS.md](../../../AGENTS.md).

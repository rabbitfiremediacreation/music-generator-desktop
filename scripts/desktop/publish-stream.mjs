// Publishes the Windows and Linux packages of a Daily or Develop build. publish-stream-macos.mjs adds the macOS one.
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { appendFile, readFile } from "node:fs/promises";
import path from "node:path";
import { promisify } from "node:util";
import { githubFeedClient, readPreviewFeed } from "./preview-feeds.mjs";
import { applicationVersions, streamTargets, validateAssets, validateReleaseVersion } from "./release-assets.mjs";

const gh = promisify(execFile);
const {
  UPDATE_STREAM: stream,
  GITHUB_REPOSITORY: repository,
  GITHUB_RUN_NUMBER: run,
  GITHUB_SHA: revision,
} = process.env;
assert(stream === "daily" || stream === "develop", "Invalid update stream");
assert(/^[1-9]\d*$/.test(run), "Invalid workflow run number");
assert(/^[a-f0-9]{40}$/.test(revision), "Invalid source revision");

const tag = `${stream}-${run}`;
const targets = streamTargets.filter(target => !target.startsWith("macos-"));
const versions = await applicationVersions(".");
const versionTag = `v${versions[0]}`;
validateReleaseVersion(versionTag, versions);

async function release(action, ...args) {
  const { stdout } = await gh("gh", ["release", action, tag, "--repo", repository, ...args]);
  return stdout;
}

let existing;
try {
  existing = JSON.parse(await release("view", "--json", "isDraft,isPrerelease,targetCommitish"));
} catch (error) {
  if (error.stderr?.trim() !== "release not found") throw error;
}
if (existing) {
  assert(existing.isPrerelease && existing.targetCommitish === revision, `Unexpected release for ${tag}`);
}
if (!existing || existing.isDraft) {
  const notes = "update-notes/release-notes.md";
  assert((await readFile(notes, "utf8")).trim(), "Missing generated update notes");
  const assets = (await Promise.all(targets.map(target =>
    validateAssets(versionTag, target, path.join("packages", `Music-Generator-${target}`), { releaseTag: tag }),
  ))).flat();
  if (!existing) {
    const channel = stream === "daily" ? "Daily" : "Develop";
    await release("create", "--target", revision, "--draft", "--prerelease",
      "--title", `${channel} ${versions[0]} (build ${run})`,
      "--notes-file", notes);
  }

  // Only the draft is mutable. A failed upload leaves the previous public build available.
  await release("upload", "--clobber", ...assets.map(asset => asset.file));
  console.log(await release("edit", "--notes-file", notes, "--draft=false", "--latest=false"));
}

const active = await readPreviewFeed(stream, githubFeedClient(repository, process.env.GH_TOKEN));
if (process.env.GITHUB_OUTPUT) await appendFile(process.env.GITHUB_OUTPUT, `active_tag=${active?.tag ?? ""}\n`);

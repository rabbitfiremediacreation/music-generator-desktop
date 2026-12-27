// Attaches the signed macOS package to the published release of its Daily or Develop build. The Sparkle feed
// follows once the package is complete, so Macs keep the previous build until then.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { githubFeedClient, hasPreviewAppcasts, publishPreviewFeeds } from "./preview-feeds.mjs";
import { publishRelease } from "./publish-release.mjs";
import { appcastName, applicationVersions, validateReleaseVersion } from "./release-assets.mjs";

const target = "macos-arm64";
const [directory] = process.argv.slice(2);
const { UPDATE_STREAM: stream, GITHUB_REPOSITORY: repository, GITHUB_RUN_NUMBER: run, GH_TOKEN: token } = process.env;
assert(directory, "Missing package directory");
assert(stream === "daily" || stream === "develop", "Invalid update stream");
assert(/^[1-9]\d*$/.test(run), "Invalid workflow run number");

const tag = `${stream}-${run}`;
const versions = await applicationVersions(".");
const versionTag = `v${versions[0]}`;
validateReleaseVersion(versionTag, versions);

const assets = await publishRelease({ repository, tag, versionTag, target, directory });
if (hasPreviewAppcasts(assets)) {
  const name = appcastName(target);
  const feeds = { [name]: await readFile(path.join(directory, name), "utf8") };
  const activeTag = await publishPreviewFeeds({ stream, run, feeds }, githubFeedClient(repository, token));
  console.log(`The ${stream} Sparkle feed points to ${activeTag}.`);
} else {
  console.log(`${tag} offers its macOS package for manual download only.`);
}

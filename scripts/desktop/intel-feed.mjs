import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { appcastName, sha256 } from "./release-assets.mjs";

const name = appcastName("macos-x64");
const feed = fileURLToPath(new URL(`intel-feed/${name}`, import.meta.url));
const digest = "b9d44858904c34c876b0e119a381b81e4745c13ee0aa6add27792069e36da976";

/**
 * Returns the unchanged, Sparkle-signed Intel feed of 0.4.1 and its checksum as release assets.
 * 0.4.1 is the final Intel release, and Intel installations read this feed from the latest stable
 * release, so every stable release republishes it to keep offering 0.4.1 instead of failing.
 */
export async function intelFeedAssets() {
  assert.equal(await sha256(feed), digest, "The final Intel feed must stay byte-identical to 0.4.1");
  const checksum = `${feed}.sha256`;
  assert.equal((await readFile(checksum, "utf8")).trimEnd(), `${digest}  ${name}`, "Invalid checksum of the final Intel feed");
  return [
    { name, file: feed, digest: `sha256:${digest}` },
    { name: `${name}.sha256`, file: checksum, digest: `sha256:${await sha256(checksum)}` },
  ];
}

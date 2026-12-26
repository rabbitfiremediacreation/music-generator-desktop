import { mkdir, readFile, rename, rm } from "node:fs/promises";
import path from "node:path";
import { download, exists, root, run } from "./native-build.mjs";

const pin = JSON.parse(await readFile(path.join(root, "models/vst3-sdk.json"), "utf8"));
export const vst3Cache = path.join(root, ".cache/desktop/vst3-host");

/** Download the pinned VST 3 SDK and JSON library. Returns the folders the CMake build needs. */
export async function prepareVst3Sdk() {
  const include = path.join(vst3Cache, "include");
  await download(pin.json.url, path.join(include, "nlohmann/json.hpp"), pin.json.sha256);
  const sdk = path.join(vst3Cache, `vst3sdk-${pin.sdk[0].revision}`);
  if (!await exists(sdk)) await unpackSdk(sdk);
  return { sdk, include };
}

/** The SDK consists of several repositories. It gets its final name only once it is complete. */
async function unpackSdk(target) {
  const unfinished = `${target}.unfinished`;
  await rm(unfinished, { recursive: true, force: true });
  for (const { folder, repository, revision, sha256 } of pin.sdk) {
    const archive = path.join(vst3Cache, `${repository}.tar.gz`);
    await download(`https://github.com/steinbergmedia/${repository}/archive/${revision}.tar.gz`, archive, sha256);
    const destination = path.join(unfinished, folder);
    await mkdir(destination, { recursive: true });
    await run("tar", ["-xf", archive, "-C", destination, "--strip-components=1"]);
    await rm(archive);
  }
  await rename(unfinished, target);
}

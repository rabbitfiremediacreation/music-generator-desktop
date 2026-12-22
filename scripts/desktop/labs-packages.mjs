import assert from "node:assert/strict";
import { readdir } from "node:fs/promises";
import path from "node:path";
import { platform } from "./common.mjs";
import { acemusicCppFolder, packagesAcemusicCpp, prepareAcemusicCpp, verifyAcemusicCpp } from "./prepare-acemusic-cpp.mjs";
import { flashVulkanFolder, packagesFlashVulkan, prepareFlashVulkan, verifyFlashVulkan } from "./prepare-flash-vulkan.mjs";

const engines = [
  { name: path.basename(flashVulkanFolder), packages: packagesFlashVulkan, prepare: prepareFlashVulkan, verify: verifyFlashVulkan },
  { name: path.basename(acemusicCppFolder), packages: packagesAcemusicCpp, prepare: prepareAcemusicCpp, verify: verifyAcemusicCpp },
];

/** The Labs engines that belong into a package, none outside the Develop stream. */
export function packagedLabsEngines(tag, buildPlatform = platform) {
  return engines.filter(engine => engine.packages(tag, buildPlatform));
}

/** The whole Labs folder is packaged, so nothing else may lie beside its engines. */
export async function verifyLabsFolder(folder, expected) {
  assert.deepEqual((await readdir(folder)).sort(), expected.map(({ name }) => name).sort(), "Unexpected Labs inventory");
  for (const { name, verify } of expected) await verify(path.join(folder, name));
}

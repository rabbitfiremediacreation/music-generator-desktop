import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import pin from "../../models/flash-vulkan-runtime.json" with { type: "json" };
import { buildBranding } from "./build-branding.mjs";
import { executableName, platform, root, run } from "./common.mjs";
import { cmakeGenerator, labsResources, prepareLabsEngine, verifyLabsFiles } from "./labs-engine.mjs";

const [, name, program] = pin.executable.split("/");
const notices = ["LICENSE", "NOTICE", "licenses/llama.cpp.LICENSE", "licenses/acestep.cpp.LICENSE", "licenses/LICENSE-jsonhpp"];

/** Values of `--language-model` that the app offers. */
const languageModels = ["lm", "lm-int8", "lm-int4"];

export const flashVulkanFolder = path.join(labsResources, name);

/** Only the Windows package of the Develop stream contains the experimental engine. */
export function packagesFlashVulkan(tag, buildPlatform = platform) {
  return buildPlatform === "windows" && buildBranding(tag) === "dev";
}

/** Check the files and the contract the app relies on. No model or graphics card is needed. */
export async function verifyFlashVulkan(folder, describe = describeProgram) {
  await verifyLabsFiles(folder, { pin, notices });
  const contract = await describe(path.join(folder, executableName(program)));
  assert.equal(contract.engine, "ace-music-flash");
  assert.equal(contract.vulkan_compiled, true, "The engine was built without Vulkan");
  assert.equal(contract.model.revision, await modelRevision(), "The engine expects different model files");
  assert.deepEqual(contract.operations.generate_audio.language_models, languageModels, "The engine offers different language models");
}

/** Build the pinned engine source unless the verified result already exists. */
export async function prepareFlashVulkan() {
  await prepareLabsEngine(flashVulkanFolder, pin, verifyFlashVulkan, async (source, build, folder) => {
    await run("cmake", ["-S", source, "-B", build, ...cmakeGenerator(), "-DBUILD_TESTING=OFF"]);
    await run("cmake", ["--build", build, "--config", "Release", "--parallel", "4"]);
    await run("cmake", ["--install", build, "--config", "Release", "--prefix", folder, "--component", "one"]);
  });
}

function describeProgram(executable) {
  return JSON.parse(execFileSync(executable, ["describe"], { encoding: "utf8", timeout: 15000 }));
}

/** The catalog pins the official repository that the app downloads the weights from. */
async function modelRevision() {
  const catalog = JSON.parse(await readFile(path.join(root, "models/catalog.json"), "utf8"));
  return catalog.models.find(({ provider }) => provider === "ace-music-flash").source.revision;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await prepareFlashVulkan();
  console.log(`Ready: ${flashVulkanFolder}`);
}

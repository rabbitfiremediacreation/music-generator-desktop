import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import pin from "../../models/flash-vulkan-runtime.json" with { type: "json" };
import { buildBranding } from "./build-branding.mjs";
import { architecture, executableName, exists, files, hash, platform, recordHashes, root, run } from "./common.mjs";
import { checkoutRevision } from "./git-checkout.mjs";

const [labs, name, program] = pin.executable.split("/");
const notices = ["LICENSE", "NOTICE", "licenses/llama.cpp.LICENSE", "licenses/acestep.cpp.LICENSE", "licenses/LICENSE-jsonhpp"];

export const labsResources = path.join(root, "src-tauri/resources", labs);
export const flashVulkanFolder = path.join(labsResources, name);

/** Only the Windows package of the Develop stream contains the experimental engine. */
export function packagesFlashVulkan(tag, buildPlatform = platform) {
  return buildPlatform === "windows" && buildBranding(tag) === "dev";
}

/**
 * Check origin, inventory, absence of weights, licenses and the contract the app relies on. No model or graphics card is needed.
 * The whole Labs folder is packaged, so nothing else may lie beside the engine.
 */
export async function verifyFlashVulkan(folder, describe = describeProgram) {
  const provenance = JSON.parse(await readFile(path.join(folder, "VERSION.desktop.json"), "utf8"));
  assert.equal(provenance.revision, pin.revision, "The Flash Vulkan engine has a different revision");
  const present = (await files(path.dirname(folder))).map(file => path.relative(folder, file).split(path.sep).join("/"));
  assert.equal(present.find(file => /\.(safetensors|gguf)$/i.test(file)), undefined, "The Labs folder contains model weights");
  assert.deepEqual(present.filter(file => file !== "VERSION.desktop.json").sort(), Object.keys(provenance.files).sort(), "Unexpected Flash Vulkan inventory");
  for (const [file, checksum] of Object.entries(provenance.files)) {
    assert.equal(await hash(path.join(folder, file)), checksum, `Flash Vulkan file failed verification: ${file}`);
  }
  for (const file of notices) assert(provenance.files[file], `Flash Vulkan license is missing: ${file}`);
  const contract = await describe(path.join(folder, executableName(program)));
  assert.equal(contract.engine, "ace-music-flash");
  assert.equal(contract.vulkan_compiled, true, "The engine was built without Vulkan");
  assert.equal(contract.model.revision, await modelRevision(), "The engine expects different model files");
}

/** Build the pinned engine source unless the verified result already exists. */
export async function prepareFlashVulkan() {
  if (await isReady()) return;
  // Windows limits the length of paths, and the shader build nests deeply.
  const work = await mkdtemp(path.join(process.env.RUNNER_TEMP || tmpdir(), "fv-"));
  try {
    const source = path.join(work, "s");
    const build = path.join(work, "b");
    await checkoutRevision(source, `${pin.source}.git`, pin.revision);
    await run("cmake", ["-S", source, "-B", build, ...generator(), "-DBUILD_TESTING=OFF"]);
    await run("cmake", ["--build", build, "--config", "Release", "--parallel", "4"]);
    await rm(flashVulkanFolder, { recursive: true, force: true });
    await mkdir(flashVulkanFolder, { recursive: true });
    await run("cmake", ["--install", build, "--config", "Release", "--prefix", flashVulkanFolder, "--component", "one"]);
    await recordHashes(flashVulkanFolder, { platform, arch: architecture, source: pin.source, revision: pin.revision });
    await verifyFlashVulkan(flashVulkanFolder);
  } finally {
    await rm(work, { recursive: true, force: true });
  }
}

async function isReady() {
  if (!await exists(flashVulkanFolder)) return false;
  return verifyFlashVulkan(flashVulkanFolder).then(() => true, () => false);
}

function generator() {
  return platform === "windows"
    ? ["-G", "Visual Studio 17 2022", "-A", "x64"]
    : ["-G", "Ninja", "-DCMAKE_BUILD_TYPE=Release"];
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

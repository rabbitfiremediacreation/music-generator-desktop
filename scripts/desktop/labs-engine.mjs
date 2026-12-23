import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { checkoutRevision } from "./git-checkout.mjs";
import { architecture, exists, files, hash, platform, recordHashes, root } from "./common.mjs";

export const labsResources = path.join(root, "src-tauri/resources/labs");

/** Check origin, inventory, checksums and licenses of a Labs engine, and that it comes without weights. */
export async function verifyLabsFiles(folder, { pin, notices }) {
  const provenance = JSON.parse(await readFile(path.join(folder, "VERSION.desktop.json"), "utf8"));
  assert.equal(provenance.revision, pin.revision, "The Labs engine has a different revision");
  const present = (await files(folder)).map(file => path.relative(folder, file).split(path.sep).join("/"));
  assert.equal(present.find(file => /\.(safetensors|gguf)$/i.test(file)), undefined, "The Labs engine contains model weights");
  assert.deepEqual(present.filter(file => file !== "VERSION.desktop.json").sort(), Object.keys(provenance.files).sort(), "Unexpected Labs engine inventory");
  for (const [file, checksum] of Object.entries(provenance.files)) {
    assert.equal(await hash(path.join(folder, file)), checksum, `Labs engine file failed verification: ${file}`);
  }
  for (const file of notices) assert(provenance.files[file], `Labs engine license is missing: ${file}`);
}

/**
 * Build a pinned Labs engine unless the verified result already exists.
 * `build` gets the checked-out source, an empty build folder and the destination.
 */
export async function prepareLabsEngine(folder, pin, verify, build) {
  if (await isReady(folder, verify)) return;
  // Windows limits the length of paths, and the shader build nests deeply.
  const work = await mkdtemp(path.join(process.env.RUNNER_TEMP || tmpdir(), "labs-"));
  try {
    const source = path.join(work, "s");
    await checkoutRevision(source, `${pin.source}.git`, pin.revision);
    await rm(folder, { recursive: true, force: true });
    await mkdir(folder, { recursive: true });
    await build(source, path.join(work, "b"), folder);
    await recordHashes(folder, { platform, arch: architecture, source: pin.source, revision: pin.revision });
    await verify(folder);
  } finally {
    await rm(work, { recursive: true, force: true });
  }
}

async function isReady(folder, verify) {
  if (!await exists(folder)) return false;
  return verify(folder).then(() => true, () => false);
}

/** Visual Studio finds its compiler by itself. Elsewhere Ninja builds one configuration. */
export function cmakeGenerator() {
  return platform === "windows"
    ? ["-G", "Visual Studio 17 2022", "-A", "x64"]
    : ["-G", "Ninja", "-DCMAKE_BUILD_TYPE=Release"];
}

import assert from "node:assert/strict";
import { cp } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { probeMacPlugin } from "./macos-plugin.mjs";
import { mlxBuilds, prepareMlxPlugin, verifyMlxPlugin } from "./mlx-plugin.mjs";
import { isAppleSilicon, root } from "./native-build.mjs";

const crate = path.join(root, "engines/ace-step-mlx");
const plugin = "trainer";
/** The app starts `trainer` in the folder of each model, whatever trains it. */
export const trainingFolder = "training/ace-step";
export const trainingPlugins = mlxBuilds.map(build => path.posix.join(build.folder, plugin));
/** Everything the folder must contain. */
export const trainingFiles = [...trainingPlugins, ...mlxBuilds.map(build => path.posix.join(build.folder, "mlx.metallib")),
  "LICENSE", "THIRD_PARTY_LICENSES.txt"];

/** Build what trains LoRAs for ACE-Step, see docs/lora-training/ace-step-mlx.md. It contains no model files. */
export async function prepareTraining(engine) {
  assert(isAppleSilicon(), "Training requires Apple Silicon");
  const folder = path.join(engine, trainingFolder);
  await prepareMlxPlugin({ crate, library: "libace_step_mlx.dylib", name: plugin, folder });
  await cp(path.join(crate, "LICENSE"), path.join(folder, "LICENSE"));
  await verifyTraining(engine);
}

export async function verifyTraining(engine) {
  const folder = path.join(engine, trainingFolder);
  verifyMlxPlugin(folder, plugin);
  // The build for the newest system does not load on an older one; the other runs everywhere.
  const refusal = await probeMacPlugin(path.join(folder, plugin), ["unknown"]);
  assert.deepEqual([refusal.status, JSON.parse(refusal.stdout)], [1, { type: "error", code: "invalid_request" }], refusal.stderr);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await prepareTraining(process.argv[2] ? path.resolve(process.argv[2]) : path.join(root, "src-tauri/resources/engine"));
}

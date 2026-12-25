import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cp, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import pin from "../../models/ace-train-runtime.json" with { type: "json" };
import { aceTrainNotices, buildAceTrain, checkoutAceTrain } from "./ace-train-source.mjs";
import { collectNotices } from "./flash-mlx-notices.mjs";
import { prepareArm64MachO, probeMacPlugin } from "./macos-plugin.mjs";
import { isAppleSilicon, root, run, target } from "./native-build.mjs";

const crate = path.join(root, "engines/ace-trainer");
/** The app starts `trainer` in the folder of each model, whatever trains it. */
export const trainingFolder = "training/ace-step";
export const trainingPlugins = ["trainer", "ace-train"];

/**
 * Build what trains LoRAs for ACE-Step. Its gradients are only verified with Metal, so no other
 * system gets it yet, see docs/lora-training/ace-step.md.
 */
export async function prepareTraining(engine, work) {
  assert(isAppleSilicon(), "Training requires Apple Silicon");
  const folder = path.join(engine, trainingFolder);
  await rm(folder, { recursive: true, force: true });
  await mkdir(folder, { recursive: true });
  const source = await checkoutAceTrain(path.join(work, "ace-train"));
  const plugins = { trainer: await buildTrainer(path.join(work, "ace-trainer")), "ace-train": await buildAceTrain(source, path.join(work, "ace-train-build")) };
  for (const [name, built] of Object.entries(plugins)) {
    const plugin = path.join(folder, name);
    await cp(built, plugin);
    await run("install_name_tool", ["-id", `@rpath/${name}`, plugin]);
    await prepareArm64MachO(plugin);
  }
  const rule = `\n${"=".repeat(80)}\n\n`;
  await writeFile(path.join(folder, "THIRD_PARTY_LICENSES.txt"), [...await aceTrainNotices(source), await collectNotices(metadata(), [])].join(rule));
  await verifyTraining(engine);
}

/** Compile the program that speaks the training protocol of the app. */
async function buildTrainer(build) {
  const env = { ...process.env, MACOSX_DEPLOYMENT_TARGET: target.minimumSystemVersion };
  await run("cargo", ["build", "--release", "--locked", "--lib", "--target-dir", build], { cwd: crate, env });
  return path.join(build, "release/libace_trainer.dylib");
}

const metadata = () => JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", "aarch64-apple-darwin"],
  { cwd: crate, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 }));

/** Check the signatures, the system-only dependencies and that both plug-ins start. */
export async function verifyTraining(engine) {
  const plugins = trainingPlugins.map(name => path.join(engine, trainingFolder, name));
  for (const plugin of plugins) {
    execFileSync("codesign", ["--verify", "--strict", plugin]);
    for (const line of execFileSync("otool", ["-L", plugin], { encoding: "utf8" }).trimEnd().split("\n").slice(2)) {
      assert(/^\s+\/(usr\/lib|System\/Library)\//.test(line), `The trainer depends on ${line.trim()}`);
    }
  }
  const [trainer, aceTrain] = plugins;
  const refusal = await probeMacPlugin(trainer, ["unknown"]);
  assert.deepEqual([refusal.status, JSON.parse(refusal.stdout)], [1, { type: "error", code: "invalid_request" }], refusal.stderr);
  const help = await probeMacPlugin(aceTrain, ["--help"]);
  const text = help.stdout + help.stderr;
  assert(help.status === 0 && text.includes("--pause-at") && text.includes("--resume-state"), `ace-train ${pin.revision} did not start: ${text}`);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const work = await mkdtemp(path.join(tmpdir(), "music-training-"));
  const engine = process.argv[2] ? path.resolve(process.argv[2]) : path.join(root, "src-tauri/resources/engine");
  try { await prepareTraining(engine, work); } finally { await rm(work, { recursive: true, force: true }); }
}

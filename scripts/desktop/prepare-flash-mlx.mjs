import assert from "node:assert/strict";
import { cp } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { probeMacPlugin } from "./macos-plugin.mjs";
import { prepareMlxPlugin, verifyMlxPlugin } from "./mlx-plugin.mjs";
import { isAppleSilicon, root } from "./native-build.mjs";

const crate = path.join(root, "engines/flash-mlx");
const plugin = "flash-mlx";

/**
 * Build the native Flash runtime. It contains no model files; see docs/ace-music-flash.md. The
 * official runtime uses the kernels for M5-class GPUs too, and the second build gives the same
 * sound as it does there.
 */
export async function prepareFlashMlx(engine) {
  assert(isAppleSilicon(), "The native Flash runtime requires Apple Silicon");
  const folder = path.join(engine, "flash-mlx");
  await prepareMlxPlugin({ crate, library: "libflash_mlx.dylib", name: plugin, folder });
  for (const name of ["LICENSE", "NOTICE"]) await cp(path.join(crate, name), path.join(folder, name));
  await verifyFlashMlx(engine);
}

export async function verifyFlashMlx(engine) {
  const folder = path.join(engine, "flash-mlx");
  verifyMlxPlugin(folder, plugin);
  // The build for the newest system does not load on an older one; the other runs everywhere.
  const probe = await probeMacPlugin(path.join(folder, plugin), ["--self-test"]);
  assert.equal(probe.stdout.trim(), "flash-mlx/1", probe.stderr);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await prepareFlashMlx(process.argv[2] ? path.resolve(process.argv[2]) : path.join(root, "src-tauri/resources/engine"));
}

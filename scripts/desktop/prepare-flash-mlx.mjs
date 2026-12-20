import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cp, mkdir, rm, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { files, isAppleSilicon, root, run } from "./native-build.mjs";
import { collectNotices } from "./flash-mlx-notices.mjs";
import { mlxSource, prepareMlxSource } from "./flash-mlx-source.mjs";
import { prepareArm64MachO, probeMacPlugin } from "./macos-plugin.mjs";

const crate = path.join(root, "engines/flash-mlx");
const nativeSources = ["metal_cpp-src", "fmt-src", "json-src", "gguflib-src"];
/**
 * MLX compiles its kernels for M5-class GPUs only for macOS 26.2 and later, and the official
 * runtime uses them there. A second build for that system gives the same sound as it does;
 * the app picks the build by the running system. Each build has its own kernel library,
 * which MLX looks for next to the plug-in.
 */
export const flashMlxBuilds = [
  { folder: "", target: "target", deployment: "14.0" },
  { folder: "macos26", target: "target/macos26", deployment: "26.2" },
];

/** Build the native Flash runtime. It contains no model files; see docs/ace-music-flash.md. */
export async function prepareFlashMlx(engine) {
  assert(isAppleSilicon(), "The native Flash runtime requires Apple Silicon");
  await prepareMlxSource();
  const folder = path.join(engine, "flash-mlx");
  await rm(folder, { recursive: true, force: true });
  for (const build of flashMlxBuilds) await prepareBuild(folder, build);
  for (const name of ["LICENSE", "NOTICE"]) await cp(path.join(crate, name), path.join(folder, name));
  await writeFile(path.join(folder, "THIRD_PARTY_LICENSES.txt"), await notices());
  await verifyFlashMlx(engine);
}

/** Xcode with the SDK for macOS 26.2, where the default one of the build host is older. */
const xcode = process.env.MUSIC_GENERATOR_FLASH_XCODE;

/** Compile one build and put its plug-in and kernel library into its folder. */
async function prepareBuild(folder, build) {
  const target = path.join(crate, build.target);
  const env = { ...process.env, MACOSX_DEPLOYMENT_TARGET: build.deployment, MLX_RS_METAL_PATH: path.join(target, "metal"),
    ...(xcode && { DEVELOPER_DIR: xcode }) };
  await run("cargo", ["build", "--release", "--locked", "--lib", "--target-dir", target], { cwd: crate, env });
  const destination = path.join(folder, build.folder);
  await mkdir(destination, { recursive: true });
  const plugin = path.join(destination, "flash-mlx");
  await cp(path.join(target, "release/libflash_mlx.dylib"), plugin);
  await run("install_name_tool", ["-id", "@rpath/flash-mlx", plugin]);
  await prepareArm64MachO(plugin);
  await cp(path.join(target, "metal/mlx.metallib"), path.join(destination, "mlx.metallib"));
}

async function notices() {
  const metadata = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", "aarch64-apple-darwin"],
    { cwd: crate, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 }));
  const marker = path.join("_deps", nativeSources[0], "LICENSE.txt");
  const license = (await files(path.join(crate, "target/release/build"))).find(file => file.endsWith(marker));
  assert(license, "The sources MLX builds with are missing from the build");
  const sources = path.dirname(path.dirname(license));
  return collectNotices(metadata, [mlxSource, ...nativeSources.map(name => path.join(sources, name))]);
}

/**
 * Check in the output of `otool -l` that the string table of a plug-in starts at a multiple of 8.
 * macOS refuses to load it otherwise ("mis-aligned LINKEDIT string pool"), even with a valid signature.
 */
export function assertStringTableAligned(plugin, loadCommands) {
  const offset = loadCommands.match(/cmd LC_SYMTAB\n(?:\s+\w+ \d+\n)*?\s+stroff (\d+)/)?.[1];
  assert(offset, `${plugin}: otool reports no string table offset (LC_SYMTAB stroff), so its alignment cannot be checked`);
  assert(Number(offset) % 8 === 0, `${plugin}: the string table starts at offset ${offset}, which is not a multiple of 8; macOS would refuse to load this plug-in`);
}

/** Check the signature, the string table and the system-only dependencies of every build, and that the plug-in starts. */
export async function verifyFlashMlx(engine) {
  for (const build of flashMlxBuilds) {
    const plugin = path.join(engine, "flash-mlx", build.folder, "flash-mlx");
    execFileSync("codesign", ["--verify", "--strict", plugin]);
    assertStringTableAligned(plugin, execFileSync("otool", ["-l", plugin], { encoding: "utf8" }));
    for (const line of execFileSync("otool", ["-L", plugin], { encoding: "utf8" }).trimEnd().split("\n").slice(2)) {
      assert(/^\s+\/(usr\/lib|System\/Library)\//.test(line), `The native Flash runtime depends on ${line.trim()}`);
    }
  }
  // The build for the newest system does not load on an older one; the other runs everywhere.
  const probe = await probeMacPlugin(path.join(engine, "flash-mlx/flash-mlx"), ["--self-test"]);
  assert.equal(probe.stdout.trim(), "flash-mlx/1", probe.stderr);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await prepareFlashMlx(process.argv[2] ? path.resolve(process.argv[2]) : path.join(root, "src-tauri/resources/engine"));
}

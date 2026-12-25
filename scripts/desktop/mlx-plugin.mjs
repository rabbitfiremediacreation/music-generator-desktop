import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cp, mkdir, rm, writeFile } from "node:fs/promises";
import path from "node:path";
import { collectNotices } from "./flash-mlx-notices.mjs";
import { mlxSource, prepareMlxSource } from "./flash-mlx-source.mjs";
import { prepareArm64MachO } from "./macos-plugin.mjs";
import { files, run } from "./native-build.mjs";

const nativeSources = ["metal_cpp-src", "fmt-src", "json-src", "gguflib-src"];
/**
 * MLX compiles its kernels for M5-class GPUs only for macOS 26.2 and later. So every plug-in is
 * built twice, and the app picks the build by the running system, see `src-tauri/src/mlx_build.rs`.
 * Each build has its own kernel library, which MLX looks for next to the plug-in.
 */
export const mlxBuilds = [
  { folder: "", target: "target", deployment: "14.0" },
  { folder: "macos26", target: "target/macos26", deployment: "26.2" },
];

/** Xcode with the SDK for macOS 26.2, where the default one of the build host is older. */
const xcode = process.env.MUSIC_GENERATOR_MLX_XCODE;

/** Compile both builds of the plug-in `name` from `crate` and put them into `folder` with all notices. */
export async function prepareMlxPlugin({ crate, library, name, folder }) {
  await prepareMlxSource();
  await rm(folder, { recursive: true, force: true });
  for (const build of mlxBuilds) await prepareBuild({ crate, library, name, folder }, build);
  await writeFile(path.join(folder, "THIRD_PARTY_LICENSES.txt"), await notices(crate));
}

async function prepareBuild({ crate, library, name, folder }, build) {
  const target = path.join(crate, build.target);
  const env = { ...process.env, MACOSX_DEPLOYMENT_TARGET: build.deployment, MLX_RS_METAL_PATH: path.join(target, "metal"),
    ...(xcode && { DEVELOPER_DIR: xcode }) };
  await run("cargo", ["build", "--release", "--locked", "--lib", "--target-dir", target], { cwd: crate, env });
  const destination = path.join(folder, build.folder);
  await mkdir(destination, { recursive: true });
  const plugin = path.join(destination, name);
  await cp(path.join(target, "release", library), plugin);
  await run("install_name_tool", ["-id", `@rpath/${name}`, plugin]);
  await prepareArm64MachO(plugin);
  await cp(path.join(target, "metal/mlx.metallib"), path.join(destination, "mlx.metallib"));
}

async function notices(crate) {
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

/** Check the signature, the string table, the oldest system and the system-only dependencies of every build. */
export function verifyMlxPlugin(folder, name) {
  for (const build of mlxBuilds) {
    const plugin = path.join(folder, build.folder, name);
    execFileSync("codesign", ["--verify", "--strict", plugin]);
    const loadCommands = execFileSync("otool", ["-l", plugin], { encoding: "utf8" });
    assertStringTableAligned(plugin, loadCommands);
    assert.equal(loadCommands.match(/cmd LC_BUILD_VERSION\n(?:.*\n){2}\s+minos (\S+)/)?.[1], build.deployment, `${plugin} is built for another system`);
    for (const line of execFileSync("otool", ["-L", plugin], { encoding: "utf8" }).trimEnd().split("\n").slice(2)) {
      assert(/^\s+\/(usr\/lib|System\/Library)\//.test(line), `${plugin} depends on ${line.trim()}`);
    }
  }
}

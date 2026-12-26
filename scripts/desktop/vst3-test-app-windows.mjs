import { execFile } from "node:child_process";
import { cp, mkdir, rm } from "node:fs/promises";
import path from "node:path";
import { root, run } from "./native-build.mjs";
import { vst3Cache } from "./prepare-vst3-sdk.mjs";
import { buildVst3Host, installVst3Folder, vst3Build } from "./vst3-host.mjs";

const folder = path.join(vst3Cache, "VST3 Host Prüfung 東京");
export const testProgram = path.join(folder, "sandbox_app.exe");

/** Build the host and a small app that uses it. */
export async function buildTestApp() {
  const manifest = path.join(root, "engines/vst3-host/client/Cargo.toml");
  const target = path.join(vst3Cache, "cargo");
  await run("cargo", ["build", "--locked", "--example", "sandbox_app", "--manifest-path", manifest, "--target-dir", target]);
  await packTestApp(path.join(target, "debug/examples/sandbox_app.exe"));
}

/** Put `program` into a folder with the host, laid out like the installed app. */
export async function packTestApp(program) {
  await buildVst3Host({ testing: true });
  await rm(folder, { recursive: true, force: true });
  await mkdir(folder, { recursive: true });
  await cp(program, testProgram);
  await installVst3Folder(path.join(folder, "vst3-host"));
}

/** Returns what the app prints, also if it fails. */
export function runTestApp(args, env = {}) {
  return new Promise(resolve => {
    execFile(testProgram, args, { env: { ...process.env, ...env }, encoding: "utf8" },
      (_, output, errors) => resolve(output + errors));
  });
}

/** A folder with the plug-ins built for the tests. ADelay is a single file there, the others are bundles. */
export async function testPlugins() {
  const built = path.join(vst3Build, "VST3/Release"), plugins = path.join(folder, "Plug-ins für Töne");
  await cp(built, plugins, { recursive: true });
  await rm(path.join(plugins, "adelay.vst3"), { recursive: true });
  await cp(path.join(built, "adelay.vst3/Contents/x86_64-win/adelay.vst3"), path.join(plugins, "adelay.vst3"));
  return plugins;
}

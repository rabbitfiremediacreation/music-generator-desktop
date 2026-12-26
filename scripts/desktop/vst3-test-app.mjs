import { cp, mkdir, realpath, rm } from "node:fs/promises";
import path from "node:path";
import { root, run } from "./native-build.mjs";
import { vst3Cache } from "./prepare-vst3-sdk.mjs";
import { buildVst3Host, installVst3Service, vst3Build } from "./vst3-host.mjs";

const source = path.join(root, "engines/vst3-host");
export const testApp = path.join(vst3Cache, "VST3 Host Test.app");
export const testProgram = path.join(testApp, "Contents/MacOS/sandbox_app");

/** Sign for this computer only, but with the restrictions of a release. */
export const signAdHoc = (file, flags = []) =>
  run("codesign", ["--force", "--sign", "-", "--options", "runtime", ...flags, file], { stdio: ["ignore", "ignore", "pipe"] });

/** Build a small app with the entitlements of Music Generator and the XPC service inside. */
export async function buildTestApp() {
  await buildVst3Host({ testing: true });
  const manifest = path.join(source, "client/Cargo.toml");
  const target = path.join(vst3Cache, "cargo");
  await run("cargo", ["build", "--locked", "--example", "sandbox_app", "--manifest-path", manifest, "--target-dir", target]);
  await rm(testApp, { recursive: true, force: true });
  await mkdir(path.dirname(testProgram), { recursive: true });
  await cp(path.join(source, "tests/app/Info.plist"), path.join(testApp, "Contents/Info.plist"));
  await cp(path.join(target, "debug/examples/sandbox_app"), testProgram);
  await installVst3Service(testApp, signAdHoc);
  // Without this fixed requirement, macOS takes every new build for another app and asks before
  // it may use its container.
  const requirement = "=designated => identifier \"de.alphatester.music-generator.vst3-host-test\"";
  await signAdHoc(testApp, ["--entitlements", path.join(root, "src-tauri/Entitlements.plist"), `-r${requirement}`]);
  await run("codesign", ["--verify", "--deep", "--strict", testApp]);
}

/** The folder with the plug-ins built for the tests. */
export const testPlugins = async () => realpath(path.join(vst3Build, "VST3/Release"));

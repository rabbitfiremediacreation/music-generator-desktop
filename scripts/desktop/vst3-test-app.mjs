import { cp, mkdir, mkdtemp, readFile, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { root, run } from "./native-build.mjs";
import { vst3Cache } from "./prepare-vst3-sdk.mjs";
import { verifyVst3Service } from "./verify-macos-sandbox.mjs";
import { buildVst3Host, installVst3Service, vst3Build } from "./vst3-host.mjs";

const source = path.join(root, "engines/vst3-host");
export const testApp = path.join(vst3Cache, "VST3 Host Test.app");
export const testProgram = path.join(testApp, "Contents/MacOS/sandbox_app");

/** Sign for this computer only, but with the restrictions of a release. */
export const signAdHoc = (file, flags = []) =>
  run("codesign", ["--force", "--sign", "-", "--options", "runtime", ...flags, file], { stdio: ["ignore", "ignore", "pipe"] });

/** Build the host and a small app that uses it. */
export async function buildTestApp() {
  const manifest = path.join(source, "client/Cargo.toml");
  const target = path.join(vst3Cache, "cargo");
  await run("cargo", ["build", "--locked", "--example", "sandbox_app", "--manifest-path", manifest, "--target-dir", target]);
  await packTestApp(path.join(target, "debug/examples/sandbox_app"));
}

/** Put `program` into an app with the entitlements of Music Generator and the XPC service inside. */
export async function packTestApp(program) {
  await buildVst3Host({ testing: true });
  await rm(testApp, { recursive: true, force: true });
  await mkdir(path.dirname(testProgram), { recursive: true });
  await cp(path.join(source, "tests/app/Info.plist"), path.join(testApp, "Contents/Info.plist"));
  await cp(program, testProgram);
  await installVst3Service(testApp, signAdHoc);
  // Without this fixed requirement, macOS takes every new build for another app and asks before
  // it may use its container.
  const requirement = "=designated => identifier \"de.alphatester.music-generator.vst3-host-test\"";
  await signAdHoc(testApp, ["--entitlements", path.join(root, "src-tauri/Entitlements.plist"), `-r${requirement}`]);
  await run("codesign", ["--verify", "--deep", "--strict", testApp]);
  await verifyVst3Service(testApp);
}

/** Start the app like the Finder does, so that macOS holds nobody else responsible for it. Returns what it prints. */
export async function runTestApp(args, env = {}) {
  const work = await mkdtemp(path.join(tmpdir(), "vst3-test-app-"));
  try {
    const [output, errors] = ["output", "errors"].map(name => path.join(work, name));
    const variables = Object.entries(env).flatMap(([name, value]) => ["--env", `${name}=${value}`]);
    await run("open", ["-g", "-n", "-W", "--stdout", output, "--stderr", errors, ...variables, testApp, "--args", ...args]);
    return await readFile(output, "utf8") + await readFile(errors, "utf8");
  } finally {
    await rm(work, { recursive: true, force: true });
  }
}

/** The folder with the plug-ins built for the tests. */
export const testPlugins = async () => realpath(path.join(vst3Build, "VST3/Release"));

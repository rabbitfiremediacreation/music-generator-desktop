// Builds the VST 3 host and checks it, up to its use from a sandboxed app. Opens no window on the
// screen and plays no sound. macOS on Apple Silicon only.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { cp, mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { createInterface } from "node:readline";
import { root, run } from "./native-build.mjs";
import { vst3Cache } from "./prepare-vst3-sdk.mjs";
import { vst3Build } from "./vst3-host.mjs";
import { buildTestApp, signAdHoc, testApp, testPlugins, testProgram } from "./vst3-test-app.mjs";

const contents = path.join(testApp, "Contents/XPCServices");

/** Process ids of programs inside the test app. */
function running(name) {
  try {
    return execFileSync("pgrep", ["-f", `${contents}/.*/${name}$`], { encoding: "utf8" }).trim().split("\n");
  } catch {
    return [];
  }
}

function isSandboxed(pid) {
  const check = "import ctypes, sys; print(ctypes.CDLL(None).sandbox_check(int(sys.argv[1]), None, 0))";
  return execFileSync("python3", ["-I", "-c", check, pid], { encoding: "utf8" }).trim() === "1";
}

/** Start the app like the Finder does, so that macOS holds nobody else responsible for it. */
async function checkSandboxedApp(plugins, work) {
  const [output, errors] = ["output", "errors"].map(name => path.join(work, name));
  await run("open", ["-g", "-n", "-W", "--stdout", output, "--stderr", errors, testApp, "--args", "check", plugins]);
  const report = await readFile(output, "utf8");
  console.log(report + await readFile(errors, "utf8"));
  assert.match(report, /^all checks passed$/m);
}

/** End the service while it works and see that the app recovers. */
async function checkLostService(plugins) {
  const app = spawn(testProgram, ["lost-service", plugins], { stdio: ["ignore", "pipe", "inherit"] });
  let last;
  for await (const line of createInterface({ input: app.stdout })) {
    last = line;
    if (line !== "waiting") { console.log(line); continue; }
    while (!running("vst3-host").length) await new Promise(resolve => setTimeout(resolve, 50));
    const [service] = running("vst3-host-service"), [host] = running("vst3-host");
    assert(isSandboxed(String(app.pid)) && !isSandboxed(service) && !isSandboxed(host));
    console.log("ok  the app is sandboxed, its service and the host process are not");
    process.kill(Number(service), "SIGKILL");
  }
  assert.equal(last, "all checks passed");
}

/** Run one job directly, without app and service, and return the messages of the host. */
async function ask(host, request, env = {}) {
  const child = spawn(host, { stdio: ["pipe", "pipe", "ignore"], env: { ...process.env, ...env } });
  child.stdin.write(JSON.stringify(request) + "\n");
  let answer = "";
  for await (const text of child.stdout) answer += text;
  return answer;
}

/** Plug-ins in the folder of the user are found without naming it, and only once if it is named. */
async function checkUsualFolders(plugins, work) {
  const home = path.join(work, "home"), folder = path.join(home, "Library/Audio/Plug-Ins/VST3");
  await cp(path.join(plugins, "adelay.vst3"), path.join(folder, "Vendor/adelay.vst3"), { recursive: true });
  for (const folders of [[], [folder]]) {
    const request = { scan: { folders, seconds_per_bundle: 10 } };
    const answer = await ask(path.join(vst3Build, "src/vst3-host"), request, { CFFIXED_USER_HOME: home });
    assert.equal(answer.match(/"name":"ADelay"/g)?.length, 1);
  }
  console.log("ok  plug-ins in the usual folder of the user are found, each once");
}

/** The entitlement is needed, and it is enough. */
async function checkLibraryValidation(plugins, work) {
  const host = path.join(work, "vst3-host");
  const request = { inspect: { bundle: path.join(plugins, "test-effects.vst3") } };
  await cp(path.join(vst3Build, "src/vst3-host"), host);
  const entitlements = path.join(root, "engines/vst3-host/src/service/Host.entitlements");
  await signAdHoc(host, ["--entitlements", entitlements]);
  assert.match(await ask(host, request), /"effect"/);
  await signAdHoc(host);
  const refused = await ask(host, request);
  assert.match(refused, /^\{"error".*"not_loaded"/);
  console.log(`ok  without its entitlement, the host cannot load the plug-in: ${refused.trim()}`);
}

const manifest = path.join(root, "engines/vst3-host/client/Cargo.toml");
const work = await mkdtemp(path.join(tmpdir(), "vst3-host-test-"));
try {
  await buildTestApp();
  const plugins = await testPlugins();
  await Promise.all([
    run("ctest", ["--test-dir", vst3Build, "--output-on-failure", "--verbose"]),
    run("cargo", ["test", "--locked", "--lib", "--manifest-path", manifest, "--target-dir", path.join(vst3Cache, "cargo")]),
    checkUsualFolders(plugins, work),
    checkLibraryValidation(plugins, work),
    // One after the other, as both look for the processes of the same app.
    checkSandboxedApp(plugins, work).then(() => checkLostService(plugins)),
  ]);
  await new Promise(resolve => setTimeout(resolve, 500));
  assert.deepEqual(running("vst3-host"), []);
  console.log("ok  no host process is left");
} finally {
  await rm(work, { recursive: true, force: true });
}

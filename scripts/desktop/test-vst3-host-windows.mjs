// Builds the VST 3 host and checks it, up to its use from an app. Opens no window on the screen and
// plays no sound. Windows x64 only, see test-vst3-host.mjs for macOS.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { cp, mkdir, rm } from "node:fs/promises";
import path from "node:path";
import { createInterface } from "node:readline";
import { root, run } from "./native-build.mjs";
import { vst3Cache } from "./prepare-vst3-sdk.mjs";
import { askVst3Host, vst3Build, vst3Output } from "./vst3-host.mjs";
import { buildTestApp, runTestApp, testPlugins, testProgram } from "./vst3-test-app-windows.mjs";

function hostsRunning() {
  const list = execFileSync("tasklist", ["/FI", "IMAGENAME eq vst3-host.exe", "/FO", "CSV", "/NH"], { encoding: "utf8" });
  return list.match(/vst3-host\.exe/g)?.length ?? 0;
}

/** Wait until so many host processes run. */
async function waitForHosts(count) {
  for (const end = Date.now() + 10_000; hostsRunning() !== count;) {
    assert(Date.now() < end, `${hostsRunning()} host processes run instead of ${count}`);
    await new Promise(resolve => setTimeout(resolve, 100));
  }
}

async function checkApp(plugins) {
  const report = await runTestApp(["check", plugins]);
  console.log(report);
  assert.match(report, /^all checks passed\r?$/m);
}

/** End the app while an effect hangs, like a crash would. */
async function checkLostApp(plugins) {
  const app = spawn(testProgram, ["lost-service", plugins], { stdio: ["ignore", "pipe", "inherit"] });
  for await (const line of createInterface({ input: app.stdout })) {
    assert.equal(line, "waiting");
    await waitForHosts(1);
    app.kill();
  }
  await waitForHosts(0);
  console.log("ok  the host ends together with the app");
}

/** Plug-ins in the folder of the user are found without naming it, and only once if it is named. */
async function checkUsualFolder(plugins) {
  const folder = path.join(process.env.LOCALAPPDATA, "Programs/Common/VST3"), vendor = path.join(folder, "Hersteller für Töne");
  await mkdir(vendor, { recursive: true });
  await cp(path.join(plugins, "adelay.vst3"), path.join(vendor, "adelay.vst3"));
  try {
    for (const folders of [[], [folder]]) {
      const answer = await askVst3Host(path.join(vst3Output, "vst3-host.exe"), { scan: { folders, seconds_per_bundle: 10 } });
      assert.equal(answer.match(/"name":"ADelay"/g)?.length, 1, answer);
    }
  } finally {
    await rm(vendor, { recursive: true });
  }
  console.log("ok  plug-ins in the usual folder of the user are found, each once");
}

const manifest = path.join(root, "engines/vst3-host/client/Cargo.toml");
await buildTestApp();
const plugins = await testPlugins();
await Promise.all([
  run("ctest", ["--test-dir", vst3Build, "-C", "Release", "--output-on-failure", "--verbose"]),
  run("cargo", ["test", "--locked", "--lib", "--manifest-path", manifest, "--target-dir", path.join(vst3Cache, "cargo")]),
  checkApp(plugins),
  // Writes into the plug-in folder of the user, so it stays off personal computers.
  process.env.CI && checkUsualFolder(plugins),
]);
// Counts all hosts, so nothing else may run by now.
await waitForHosts(0);
await checkLostApp(plugins);

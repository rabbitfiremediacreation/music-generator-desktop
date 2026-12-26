import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { cp, rm } from "node:fs/promises";
import path from "node:path";
import { cmakeGenerator } from "./labs-engine.mjs";
import { executableName, exists, platform, root, run } from "./native-build.mjs";
import { prepareVst3Sdk, vst3Cache } from "./prepare-vst3-sdk.mjs";

const source = path.join(root, "engines/vst3-host");
export const vst3Build = path.join(vst3Cache, "build");
/** The built programs. Visual Studio adds a folder for the configuration. */
export const vst3Output = path.join(vst3Build, platform === "windows" ? "src/Release" : "src");
/** Where the Windows packages take the host from. */
export const vst3Resources = path.join(root, "src-tauri/resources/vst3-host");
const sdkLicense = "VST-3-SDK-LICENSE.txt", jsonLicense = "nlohmann-json-LICENSE.txt";

/** Build vst3-host, on macOS with its XPC service. With testing also the test programs and plug-ins. */
export async function buildVst3Host({ testing = false } = {}) {
  const { sdk, include } = await prepareVst3Sdk();
  await run("cmake", ["-S", source, "-B", vst3Build, ...cmakeGenerator(), "-Wno-dev",
    `-DVST3_SDK=${sdk}`, `-DJSON_INCLUDE=${include}`, `-DBUILD_TESTING=${testing ? "ON" : "OFF"}`]);
  await run("cmake", ["--build", vst3Build, "--config", "Release", "--parallel"]);
}

async function copyLicenses(folder) {
  const { sdk } = await prepareVst3Sdk();
  await cp(path.join(sdk, "LICENSE.txt"), path.join(folder, sdkLicense));
  await cp(path.join(root, "licenses", jsonLicense), path.join(folder, jsonLicense));
}

/** Put the finished host for Windows and its licences into a folder of its own. */
export async function installVst3Folder(folder) {
  const host = executableName("vst3-host");
  await rm(folder, { recursive: true, force: true });
  await cp(path.join(vst3Output, host), path.join(folder, host));
  await copyLicenses(path.join(folder, "licenses"));
}

/** Check that the folder of a package is complete and its host starts. */
export async function verifyVst3Folder(folder) {
  const host = path.join(folder, executableName("vst3-host"));
  for (const file of [host, ...[sdkLicense, jsonLicense].map(name => path.join(folder, "licenses", name))]) {
    assert(await exists(file), `VST 3 host file is missing: ${file}`);
  }
  const answer = await askVst3Host(host, { inspect: { bundle: path.join(folder, "missing.vst3") } });
  assert.match(answer, /"missing"/, "The VST 3 host does not start");
  console.log(`Verified the VST 3 host: ${answer.trim()}`);
}

/** Run one job directly, without an app, and return the messages of the host. */
export async function askVst3Host(host, request, env = {}) {
  const child = spawn(host, { stdio: ["pipe", "pipe", "ignore"], env: { ...process.env, ...env } });
  child.stdin.write(JSON.stringify(request) + "\n");
  let answer = "";
  for await (const text of child.stdout) answer += text;
  return answer;
}

/** The XPC service in an app with its two programs. */
export function vst3Programs(app) {
  const service = path.join(app, "Contents/XPCServices/de.alphatester.music-generator.vst3-host.xpc");
  const [host, launcher] = ["vst3-host", "vst3-host-service"].map(name => path.join(service, "Contents/MacOS", name));
  return { service, host, launcher };
}

/**
 * Put the finished XPC service into Contents/XPCServices of an app and sign it. Sign the app
 * afterwards. `sign(file, flags)` is the one from macos-signing.mjs.
 */
export async function installVst3Service(app, sign) {
  const { service, host, launcher } = vst3Programs(app);
  await rm(service, { recursive: true, force: true });
  await cp(path.join(source, "src/service/Info.plist"), path.join(service, "Contents/Info.plist"));
  for (const program of [host, launcher]) await cp(path.join(vst3Output, path.basename(program)), program);
  await copyLicenses(path.join(service, "Contents/Resources/licenses"));
  // Only the program that loads plug-ins may load code with foreign signatures.
  await sign(host, ["--entitlements", path.join(source, "src/service/Host.entitlements")]);
  await sign(service);
}

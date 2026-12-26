import { cp, mkdir, rm } from "node:fs/promises";
import path from "node:path";
import { root, run } from "./native-build.mjs";
import { prepareVst3Sdk, vst3Cache } from "./prepare-vst3-sdk.mjs";

const source = path.join(root, "engines/vst3-host");
export const vst3Build = path.join(vst3Cache, "build");
export const vst3ServiceName = "de.alphatester.music-generator.vst3-host.xpc";

/** Build vst3-host and its XPC service, with testing also the test programs and plug-ins. */
export async function buildVst3Host({ testing = false } = {}) {
  const { sdk, include } = await prepareVst3Sdk();
  await run("cmake", ["-S", source, "-B", vst3Build, "-G", "Ninja", "-Wno-dev",
    `-DVST3_SDK=${sdk}`, `-DJSON_INCLUDE=${include}`, `-DBUILD_TESTING=${testing ? "ON" : "OFF"}`]);
  await run("cmake", ["--build", vst3Build]);
}

/**
 * Put the finished XPC service into Contents/XPCServices of an app and sign it. Sign the app
 * afterwards. `sign(file, flags)` is the one from macos-signing.mjs.
 */
export async function installVst3Service(app, sign) {
  const service = path.join(app, "Contents/XPCServices", vst3ServiceName);
  const programs = path.join(service, "Contents/MacOS");
  await rm(service, { recursive: true, force: true });
  await mkdir(programs, { recursive: true });
  await cp(path.join(source, "src/service/Info.plist"), path.join(service, "Contents/Info.plist"));
  for (const name of ["vst3-host", "vst3-host-service"]) await cp(path.join(vst3Build, "src", name), path.join(programs, name));
  // Only the program that loads plug-ins may load code with foreign signatures.
  await sign(path.join(programs, "vst3-host"), ["--entitlements", path.join(source, "src/service/Host.entitlements")]);
  await sign(service);
}

import { cp, rm } from "node:fs/promises";
import path from "node:path";
import { root, run } from "./native-build.mjs";
import { prepareVst3Sdk, vst3Cache } from "./prepare-vst3-sdk.mjs";

const source = path.join(root, "engines/vst3-host");
export const vst3Build = path.join(vst3Cache, "build");
const jsonLicense = "nlohmann-json-LICENSE.txt";

/** Build vst3-host and its XPC service, with testing also the test programs and plug-ins. */
export async function buildVst3Host({ testing = false } = {}) {
  const { sdk, include } = await prepareVst3Sdk();
  await run("cmake", ["-S", source, "-B", vst3Build, "-G", "Ninja", "-Wno-dev",
    `-DVST3_SDK=${sdk}`, `-DJSON_INCLUDE=${include}`, `-DBUILD_TESTING=${testing ? "ON" : "OFF"}`]);
  await run("cmake", ["--build", vst3Build]);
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
  for (const program of [host, launcher]) await cp(path.join(vst3Build, "src", path.basename(program)), program);
  const { sdk } = await prepareVst3Sdk(), licenses = path.join(service, "Contents/Resources/licenses");
  await cp(path.join(sdk, "LICENSE.txt"), path.join(licenses, "VST-3-SDK-LICENSE.txt"));
  await cp(path.join(root, "licenses", jsonLicense), path.join(licenses, jsonLicense));
  // Only the program that loads plug-ins may load code with foreign signatures.
  await sign(host, ["--entitlements", path.join(source, "src/service/Host.entitlements")]);
  await sign(service);
}

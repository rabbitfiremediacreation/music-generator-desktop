import { spawnSync } from "node:child_process";
import { cp, mkdir, readdir, stat } from "node:fs/promises";
import path from "node:path";
import { audioCppDirectory, audioCppRuntime as pin, download, executableName, files, platform, root, run, target } from "./common.mjs";
import { prepareAudioCppSdk } from "./audio-cpp-sdk.mjs";
import { prepareAudioCppSoxr, soxrVersion } from "./prepare-audio-cpp-soxr.mjs";
import { pluginLinkerFlags, probeMacPlugin } from "./macos-plugin.mjs";

export async function prepareAudioCpp(engineFolder, cache, work) {
  const sdk = await prepareAudioCppSdk(cache, work);
  const folder = path.join(engineFolder, audioCppDirectory);
  const launcher = path.join(folder, executableName("audiocpp_cli"));
  await mkdir(path.join(folder, "model_specs"), { recursive: true });
  await cp(path.join(sdk, "LICENSE"), path.join(folder, "LICENSE"));
  await copyModelSpecs(folder, cache);
  await prepareAudioCppSoxr(folder, cache, work);
  if (platform === "macos") await buildMacLauncher(sdk, folder, launcher);
  else await buildLauncher(sdk, folder, launcher, work);
  await verifyAudioCpp(launcher);
}

async function copyModelSpecs(folder, cache) {
  for (const spec of pin.model_specs) {
    const specFile = path.join(cache, `audio-cpp-${pin.revision}-${path.basename(spec.path)}`);
    await download(`https://raw.githubusercontent.com/0xShug0/audio.cpp/${pin.revision}/${spec.path}`, specFile, spec.sha256);
    if ((await stat(specFile)).size !== spec.bytes) throw new Error(`Wrong size for pinned audio.cpp spec: ${spec.path}`);
    await cp(specFile, path.join(folder, spec.path));
  }
}

async function buildMacLauncher(sdk, folder, launcher) {
  const library = path.join(folder, "libaudiocpp.0.dylib");
  await cp(path.join(sdk, "libs/libaudiocpp.0.1.0.dylib"), library);
  await run("xcrun", [
    "clang++", "-arch", "arm64", `-mmacosx-version-min=${target.minimumSystemVersion}`, "-std=c++20", "-O2",
    "-I", path.join(sdk, "include"), path.join(root, "scripts/desktop/audio-cpp-launcher.cpp"),
    path.join(root, "scripts/desktop/engine-sandbox.mm"), library, "-framework", "Foundation",
    ...pluginLinkerFlags, "-Wl,-rpath,@loader_path", "-o", launcher,
  ]);
  await run("codesign", ["--force", "--sign", "-", library]);
  await run("codesign", ["--force", "--sign", "-", launcher]);
}

/** GGML finds its CPU and Vulkan backends next to the launcher. */
async function buildLauncher(sdk, folder, launcher, work) {
  const build = path.join(work, "audio-cpp-launcher");
  const generator = platform === "windows" ? ["-G", "Visual Studio 17 2022", "-A", "x64"] : [];
  await run("cmake", [
    "-S", path.join(root, "scripts/desktop/audio-cpp-runtime"), "-B", build, ...generator,
    "-DCMAKE_BUILD_TYPE=Release", `-DAUDIOCPP_SDK=${sdk.split(path.sep).join("/")}`,
  ]);
  await run("cmake", ["--build", build, "--config", "Release"]);
  for (const name of await readdir(path.join(sdk, "libs"))) {
    if (/\.(dll|so(\.\d+)*)$/.test(name)) await cp(path.join(sdk, "libs", name), path.join(folder, name));
  }
  const built = (await files(build)).find(file => path.basename(file) === path.basename(launcher));
  await cp(built, launcher);
}

/** Run the launcher's model-free checks, which load the library and SOXR from its own folder. */
export async function verifyAudioCpp(launcher) {
  const probe = { encoding: "utf8", timeout: 300000 };
  const check = async (flag, expected) => {
    const result = platform === "macos"
      ? await probeMacPlugin(launcher, [flag], probe)
      : spawnSync(launcher, [flag], probe);
    if (result.status !== 0 || result.stdout.trim() !== expected) {
      throw new Error(`audio.cpp runtime failed ${flag}: ${result.error || result.stderr || result.stdout}`);
    }
  };
  await check("--version", `audio.cpp ${pin.version}`);
  await check("--check-soxr", `libsoxr-${soxrVersion}`);
  await check("--check-separation", "htdemucs htdemucs_6stems");
  if (platform !== "linux") await check("--check-conversion", "rvc soulx_singer");
}

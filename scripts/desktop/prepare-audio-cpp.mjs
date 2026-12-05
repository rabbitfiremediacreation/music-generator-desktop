import { cp, mkdir, stat } from "node:fs/promises";
import path from "node:path";
import { audioCppDirectory, audioCppRuntime as pin, audioCppSupported, download, root, run, target } from "./common.mjs";
import { prepareAudioCppSoxr, soxrVersion } from "./prepare-audio-cpp-soxr.mjs";
import { pluginLinkerFlags, probeMacPlugin } from "./macos-plugin.mjs";

export async function prepareAudioCpp(engineFolder, cache, work) {
  if (!audioCppSupported(target)) return;

  const { macos_arm64_metal: archive, model_specs: specs, revision } = pin;
  const archiveFile = path.join(cache, `audio-cpp-${revision}-macos-arm64.tar.gz`);
  await download(archive.url, archiveFile, archive.sha256);
  if ((await stat(archiveFile)).size !== archive.bytes) {
    throw new Error("Wrong size for pinned audio.cpp input");
  }

  const sdk = path.join(work, "audio-cpp-sdk");
  const folder = path.join(engineFolder, audioCppDirectory);
  const library = path.join(folder, "libaudiocpp.0.dylib");
  const launcher = path.join(folder, "audiocpp_cli");
  await mkdir(sdk);
  // Extract the C SDK components used by the native launcher.
  await run("tar", ["-xf", archiveFile, "-C", sdk, "./include/audiocpp.h", "./libs/libaudiocpp.0.1.0.dylib", "./LICENSE"]);
  await mkdir(path.join(folder, "model_specs"), { recursive: true });
  await cp(path.join(sdk, "libs/libaudiocpp.0.1.0.dylib"), library);
  await cp(path.join(sdk, "LICENSE"), path.join(folder, "LICENSE"));
  for (const spec of specs) {
    const specFile = path.join(cache, `audio-cpp-${revision}-${path.basename(spec.path)}`);
    await download(`https://raw.githubusercontent.com/0xShug0/audio.cpp/${revision}/${spec.path}`, specFile, spec.sha256);
    if ((await stat(specFile)).size !== spec.bytes) throw new Error(`Wrong size for pinned audio.cpp spec: ${spec.path}`);
    await cp(specFile, path.join(folder, spec.path));
  }
  await prepareAudioCppSoxr(folder, cache, work);
  await run("xcrun", [
    "clang++", "-arch", "arm64", `-mmacosx-version-min=${target.minimumSystemVersion}`, "-std=c++20", "-O2",
    "-I", path.join(sdk, "include"), path.join(root, "scripts/desktop/audio-cpp-launcher.cpp"),
    path.join(root, "scripts/desktop/engine-sandbox.mm"), library, "-framework", "Foundation",
    ...pluginLinkerFlags, "-Wl,-rpath,@loader_path", "-o", launcher,
  ]);
  await run("codesign", ["--force", "--sign", "-", library]);
  await run("codesign", ["--force", "--sign", "-", launcher]);
  const probe = { encoding: "utf8", timeout: 300000 };
  const version = await probeMacPlugin(launcher, ["--version"], probe);
  if (version.status !== 0 || version.stdout.trim() !== `audio.cpp ${pin.version}`) {
    throw new Error("Pinned audio.cpp runtime did not report the expected version");
  }
  const soxr = await probeMacPlugin(launcher, ["--check-soxr"], probe);
  if (soxr.status !== 0 || soxr.stdout.trim() !== `libsoxr-${soxrVersion}`) {
    throw new Error("Bundled SOXR did not report the expected version");
  }
  const separation = await probeMacPlugin(launcher, ["--check-separation"], probe);
  if (separation.status !== 0 || separation.stdout.trim() !== "htdemucs htdemucs_6stems") {
    throw new Error(`Pinned audio.cpp runtime is missing HTDemucs: ${separation.stderr}`);
  }
}

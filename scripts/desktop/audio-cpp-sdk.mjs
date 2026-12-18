import assert from "node:assert/strict";
import { cp, lstat, mkdir, stat } from "node:fs/promises";
import path from "node:path";
import { audioCppRuntime as pin, download, files, platform, run } from "./common.mjs";
import { checkoutRevision } from "./git-checkout.mjs";

const archives = {
  macos: { ...pin.macos_arm64_metal, name: "macos-arm64.tar.gz" },
  windows: { ...pin.windows_x64_vulkan, name: "windows-x64.zip" },
};

/** Unpack or build the pinned C SDK as include/, libs/ and LICENSE. */
export async function prepareAudioCppSdk(cache, work) {
  const sdk = path.join(work, "audio-cpp-sdk");
  await mkdir(sdk);
  if (platform === "linux") await buildSdk(sdk, work);
  else await unpackSdk(sdk, cache, archives[platform]);
  return sdk;
}

async function unpackSdk(sdk, cache, archive) {
  const file = path.join(cache, `audio-cpp-${pin.revision}-${archive.name}`);
  await download(archive.url, file, archive.sha256);
  assert.equal((await stat(file)).size, archive.bytes, "Wrong size for pinned audio.cpp input");
  await run(platform === "windows" ? "tar.exe" : "tar", ["-xf", file, "-C", sdk]);
}

// The upstream Linux libraries need glibc 2.38, which Ubuntu 22.04 does not have.
async function buildSdk(sdk, work) {
  const source = path.join(work, "audio-cpp");
  const build = path.join(work, "audio-cpp-build");
  const { repository, models } = pin.linux_x64_vulkan;
  await checkoutRevision(source, repository, pin.revision);
  await run("cmake", [
    "-S", source, "-B", build, "-G", "Ninja", "-DCMAKE_BUILD_TYPE=Release",
    "-DCMAKE_C_COMPILER=gcc-12", "-DCMAKE_CXX_COMPILER=g++-12",
    "-DAUDIOCPP_BUILD_C_API=ON", `-DAUDIOCPP_VERSION=${pin.version}`,
    "-DAUDIOCPP_MODEL_SET=custom", `-DAUDIOCPP_MODELS=${models.join(",")}`,
    "-DENGINE_ENABLE_VULKAN=ON", "-DENGINE_ENABLE_CUDA=OFF", "-DENGINE_ENABLE_LLAMAFILE=OFF",
    "-DENGINE_ENABLE_CPU_ALL_VARIANTS=ON",
  ]);
  await run("cmake", ["--build", build, "--target", "audiocpp", "--parallel", "4"]);
  await mkdir(path.join(sdk, "include"));
  await mkdir(path.join(sdk, "libs"));
  await cp(path.join(source, "include/audiocpp.h"), path.join(sdk, "include/audiocpp.h"));
  await cp(path.join(source, "LICENSE"), path.join(sdk, "LICENSE"));
  for (const file of await files(build)) {
    const name = path.basename(file);
    if (!/^lib(audiocpp|ggml).*\.so/.test(name) || (await lstat(file)).isSymbolicLink()) continue;
    await cp(file, path.join(sdk, "libs", soname(name)));
  }
}

/** Programs load libggml.so.0.12.0 as libggml.so.0. */
function soname(name) {
  return name.replace(/(\.so\.\d+)\..+$/, "$1");
}

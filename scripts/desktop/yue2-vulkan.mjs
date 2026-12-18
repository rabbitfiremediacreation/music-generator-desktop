import { appendFile, cp } from "node:fs/promises";
import path from "node:path";
import { platform, root, run } from "./common.mjs";

// Run on every x86-64 processor; the model itself runs on the GPU.
const processorExtensions = ["SSE42", "AVX", "AVX2", "AVX512", "BMI2", "FMA", "F16C"];

/** Build the upstream programs with a static Vulkan backend. */
export async function buildYue2Programs(source, build, programs) {
  if (platform === "windows") await patchWindowsPrograms(source, programs);
  await run("cmake", [
    "-S", source, "-B", build, ...platformOptions(),
    "-DBUILD_SHARED_LIBS=OFF", "-DGGML_BACKEND_DL=OFF", "-DGGML_VULKAN=ON",
    "-DGGML_NATIVE=OFF", "-DGGML_OPENMP=OFF", ...processorExtensions.map(name => `-DGGML_${name}=OFF`),
  ]);
  await run("cmake", ["--build", build, "--config", "Release", "--target", ...programs, "--parallel", "4"]);
}

function platformOptions() {
  if (platform === "windows") return ["-G", "Visual Studio 17 2022", "-A", "x64", "-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded"];
  return ["-G", "Ninja", "-DCMAKE_BUILD_TYPE=Release", "-DCMAKE_SKIP_RPATH=ON"];
}

/** Use UTF-8 arguments and paths, and load the graphics driver only when a song is generated. */
async function patchWindowsPrograms(source, programs) {
  const manifest = "desktop-utf8.manifest";
  await cp(path.join(root, "scripts/desktop/windows-utf8.manifest"), path.join(source, manifest));
  await appendFile(path.join(source, "CMakeLists.txt"), programs.map(name => `
target_sources(${name} PRIVATE ${manifest})
target_link_libraries(${name} PRIVATE delayimp)
target_link_options(${name} PRIVATE "/DELAYLOAD:vulkan-1.dll")
`).join(""));
}

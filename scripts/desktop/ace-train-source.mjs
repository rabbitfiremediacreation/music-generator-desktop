import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import pin from "../../models/ace-train-runtime.json" with { type: "json" };
import { root, run, target } from "./native-build.mjs";

const project = "project(acestep-ggml LANGUAGES C CXX)";
const vst = /# ─+\n# VST3 Hosting Library/;

/** Fetch the engine folder of the pinned commit. The rest of the project is its own app. */
export async function checkoutAceTrain(folder) {
  const git = (...args) => run("git", args, { cwd: folder });
  await run("git", ["init", "--quiet", folder]);
  await git("remote", "add", "origin", pin.repository);
  await git("sparse-checkout", "set", "--no-cone", "/engine/", "/LICENSE", "/.gitmodules");
  await git("fetch", "--quiet", "--depth", "1", "--no-tags", "--filter=blob:none", "origin", pin.revision);
  await git("checkout", "--quiet", "--detach", "FETCH_HEAD");
  await git("submodule", "update", "--init", "--depth", "1", "engine/ggml");
  const ggml = execFileSync("git", ["rev-parse", "HEAD"], { cwd: path.join(folder, "engine/ggml"), encoding: "utf8" }).trim();
  assert.equal(ggml, pin.ggml_revision, "ace-train GGML revision mismatch");
  return path.join(folder, "engine");
}

/**
 * Add the plug-in to the end of the pinned CMakeLists.txt. It replaces the VST3 host, which nothing
 * here needs and whose sources are not fetched. The code of ace-train itself stays unchanged.
 */
export function withPlugin(cmake, plugin) {
  const end = cmake.search(vst);
  assert(cmake.includes(project) && end > 0, "The CMake project of ace-train changed");
  return `${cmake.slice(0, end).replace(project, "project(acestep-ggml LANGUAGES C CXX OBJC OBJCXX)")}include("${plugin}")\n`;
}

/** Build ace-train as a sandboxed plug-in with a static Metal backend. Returns its path. */
export async function buildAceTrain(source, build) {
  const cmake = path.join(source, "CMakeLists.txt");
  await writeFile(cmake, withPlugin(await readFile(cmake, "utf8"), path.join(root, "scripts/desktop/ace-train-plugin.cmake")));
  await run("cmake", [
    "-S", source, "-B", build, "-DCMAKE_BUILD_TYPE=Release",
    "-DBUILD_SHARED_LIBS=OFF", "-DCMAKE_POSITION_INDEPENDENT_CODE=ON", "-DGGML_BACKEND_DL=OFF", "-DGGML_NATIVE=OFF", "-DGGML_OPENMP=OFF",
    "-DGGML_ACCELERATE=ON", "-DGGML_BLAS=ON", "-DGGML_BLAS_VENDOR=Apple",
    "-DGGML_METAL=ON", "-DGGML_METAL_EMBED_LIBRARY=ON",
    "-DCMAKE_OSX_ARCHITECTURES=arm64", `-DCMAKE_OSX_DEPLOYMENT_TARGET=${target.minimumSystemVersion}`,
  ]);
  await run("cmake", ["--build", build, "--config", "Release", "--target", "ace-train-plugin", "--parallel", "4"]);
  return path.join(build, "plugin/ace-train");
}

/** The first comment of a source file, which carries the license of the bundled single-file libraries. */
const header = async file => (await readFile(file, "utf8")).match(/\/\*[\s\S]+?\*\//)?.[0];

/** The licenses of everything linked into the plug-in. */
export async function aceTrainNotices(source) {
  const license = file => readFile(path.join(source, file), "utf8");
  const notices = [
    ["HOT-Step CPP (MIT)", await license("../LICENSE")],
    ["acestep.cpp (MIT)", await license("LICENSE")],
    ["ggml (MIT)", await license("ggml/LICENSE")],
    ["LuaJIT (MIT)", await license("vendor/luajit/COPYRIGHT")],
    ["yyjson (MIT)", await header(path.join(source, "vendor/yyjson/yyjson.h"))],
    ["pocketfft (BSD-3-Clause)", await header(path.join(source, "vendor/pocketfft/pocketfft_hdronly.h"))],
    ["minimp3 (CC0-1.0)", await header(path.join(source, "vendor/minimp3/minimp3.h"))],
  ];
  return notices.map(([title, text]) => {
    assert(/copyright/i.test(text ?? ""), `The license of ${title} is missing`);
    return `${title}\n\n${text.trim()}\n`;
  });
}

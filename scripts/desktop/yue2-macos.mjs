import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cp, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { root, run, target } from "./common.mjs";
import { probeMacPlugin } from "./macos-plugin.mjs";

/** Build each upstream program as a sandboxed plug-in with a static Metal backend. */
export async function buildYue2Plugins(source, build, programs) {
  await cp(path.join(root, "scripts/desktop/engine-sandbox.mm"), path.join(source, "desktop-sandbox.mm"));
  await cp(path.join(root, "scripts/desktop/macos-plugin-main.cpp"), path.join(source, "desktop-plugin-main.cpp"));
  const cmake = path.join(source, "CMakeLists.txt");
  const original = await readFile(cmake, "utf8");
  const project = "project(yue2-ggml LANGUAGES C CXX)";
  assert(original.includes(project), "YuE2 CMake project declaration changed");
  const plugins = programs.map(name =>
    `get_target_property(plugin_sources ${name} SOURCES)
get_target_property(plugin_includes ${name} INCLUDE_DIRECTORIES)
get_target_property(plugin_libraries ${name} LINK_LIBRARIES)
get_target_property(plugin_dependencies ${name} MANUALLY_ADDED_DEPENDENCIES)
add_library(${name}-plugin SHARED \${plugin_sources} desktop-sandbox.mm desktop-plugin-main.cpp)
if(plugin_dependencies)
    add_dependencies(${name}-plugin \${plugin_dependencies})
endif()
target_compile_definitions(${name}-plugin PRIVATE main=music_generator_upstream_main)
target_include_directories(${name}-plugin PRIVATE \${plugin_includes})
target_link_libraries(${name}-plugin PRIVATE \${plugin_libraries} "-framework Foundation")
target_link_options(${name}-plugin PRIVATE "LINKER:-exported_symbol,_music_generator_engine_main_v1")
set_target_properties(${name}-plugin PROPERTIES OUTPUT_NAME ${name} PREFIX "" SUFFIX "")`
  ).join("\n");
  await writeFile(cmake, `${original.replace(project, "project(yue2-ggml LANGUAGES C CXX OBJC OBJCXX)")}\n${plugins}\n`);
  await run("cmake", [
    "-S", source, "-B", build, "-DCMAKE_BUILD_TYPE=Release",
    "-DBUILD_SHARED_LIBS=OFF", "-DCMAKE_POSITION_INDEPENDENT_CODE=ON", "-DGGML_BACKEND_DL=OFF", "-DGGML_NATIVE=OFF", "-DGGML_OPENMP=OFF",
    "-DGGML_ACCELERATE=ON", "-DGGML_BLAS=ON", "-DGGML_BLAS_VENDOR=Apple",
    "-DGGML_METAL=ON", "-DGGML_METAL_EMBED_LIBRARY=ON",
    "-DCMAKE_OSX_ARCHITECTURES=arm64", `-DCMAKE_OSX_DEPLOYMENT_TARGET=${target.minimumSystemVersion}`,
  ]);
  const targets = programs.map(name => `${name}-plugin`);
  await run("cmake", ["--build", build, "--config", "Release", "--target", ...targets, "--parallel", "4"]);
  for (const name of programs) await run("codesign", ["--force", "--sign", "-", path.join(build, name)]);
}

/** Check the signature and system-only dependencies, then return the plug-in's help output. */
export async function probeYue2Plugin(plugin) {
  execFileSync("codesign", ["--verify", "--strict", plugin]);
  const dependencies = execFileSync("otool", ["-L", plugin], { encoding: "utf8" });
  for (const line of dependencies.trimEnd().split("\n").slice(2)) {
    assert(/^\s+\/(usr\/lib|System\/Library)\//.test(line), `YuE2 runner depends on ${line.trim()}`);
  }
  return probeMacPlugin(plugin, ["--help"]);
}

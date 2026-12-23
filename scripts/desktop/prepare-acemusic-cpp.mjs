import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { appendFile, cp, mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import pin from "../../models/acemusic-cpp-runtime.json" with { type: "json" };
import { buildBranding } from "./build-branding.mjs";
import { executableName, hash, platform, root, run } from "./common.mjs";
import { cmakeGenerator, labsResources, prepareLabsEngine, verifyLabsFiles } from "./labs-engine.mjs";

const [, name, program] = pin.executable.split("/");
export const languagePatch = path.join(root, "scripts/desktop/patches/acemusic-language.patch");

// Run on every x86-64 processor; the model itself runs on the GPU.
const processorExtensions = ["SSE42", "AVX", "AVX2", "AVX512", "BMI2", "FMA", "F16C"];

/** License texts that the source keeps as files of their own, and those this project keeps. */
const licenseFiles = {
  "LICENSE": "LICENSE",
  "licenses/ACE-Music-V1-Flash.LICENSE": "src/ACE-Music-V1-Flash.LICENSE",
  "licenses/ggml.LICENSE": "ggml/LICENSE",
};
const ownLicenseFiles = {
  "licenses/langid.py.LICENSE": "licenses/langid.py-LICENSE.txt",
  "licenses/py3langid.LICENSE": "licenses/py3langid-LICENSE.txt",
};
/** Libraries that state their license only in the first comment of a header. */
const licenseHeaders = {
  "licenses/yyjson.LICENSE": "vendor/yyjson/yyjson.h",
  "licenses/minimp3.LICENSE": "vendor/minimp3/minimp3.h",
};
export const patchNotice = "PATCH.diff";
export const acemusicCppNotices = [...[licenseFiles, ownLicenseFiles, licenseHeaders].flatMap(Object.keys), patchNotice];

export const acemusicCppFolder = path.join(labsResources, name);

/** Only the Windows and Linux packages of the Develop stream contain the experimental engine. */
export function packagesAcemusicCpp(tag, buildPlatform = platform) {
  return ["windows", "linux"].includes(buildPlatform) && buildBranding(tag) === "dev";
}

/** Check the files and that the program starts as the pinned version. No model or graphics card is needed. */
export async function verifyAcemusicCpp(folder, usage = readUsage) {
  await verifyLabsFiles(folder, { pin, notices: acemusicCppNotices });
  assert.equal(await hash(path.join(folder, patchNotice)), await hash(languagePatch), "The engine was built with a different patch");
  const text = await usage(path.join(folder, executableName(program)));
  assert(text.includes(`acemusic.cpp ${pin.revision.slice(0, 7)}`), "The engine reports a different version");
  for (const option of ["--lm", "--dit", "--decoder", "--request", "--out", "--device", "--low-vram"]) {
    assert(text.includes(option), `The engine lacks the option ${option}`);
  }
}

/** Build the pinned engine source unless the verified result already exists. */
export async function prepareAcemusicCpp() {
  await prepareLabsEngine(acemusicCppFolder, pin, verifyAcemusicCpp, async (source, build, folder) => {
    await run("git", ["submodule", "update", "--init", "--depth", "1"], { cwd: source });
    await run("git", ["apply", languagePatch], { cwd: source });
    if (platform === "windows") await patchWindowsProgram(source);
    await run("cmake", [
      "-S", source, "-B", build, ...cmakeGenerator(), ...platformOptions(),
      "-DBUILD_SHARED_LIBS=OFF", "-DGGML_BACKEND_DL=OFF", "-DGGML_VULKAN=ON", "-DGGML_METAL=OFF", "-DGGML_BLAS=OFF",
      "-DGGML_NATIVE=OFF", "-DGGML_OPENMP=OFF", ...processorExtensions.map(extension => `-DGGML_${extension}=OFF`),
    ]);
    await run("cmake", ["--build", build, "--config", "Release", "--target", program, "--parallel", "4"]);
    const output = platform === "windows" ? path.join(build, "Release") : build;
    await cp(path.join(output, executableName(program)), path.join(folder, executableName(program)));
    await copyNotices(source, folder);
  });
}

function platformOptions() {
  return platform === "windows" ? ["-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded"] : ["-DCMAKE_SKIP_RPATH=ON"];
}

/** Use UTF-8 arguments and paths, and load the graphics driver only when it is needed. */
async function patchWindowsProgram(source) {
  const manifest = "desktop-utf8.manifest";
  await cp(path.join(root, "scripts/desktop/windows-utf8.manifest"), path.join(source, manifest));
  await appendFile(path.join(source, "CMakeLists.txt"), `
target_sources(${program} PRIVATE ${manifest})
target_link_libraries(${program} PRIVATE delayimp)
target_link_options(${program} PRIVATE "/DELAYLOAD:vulkan-1.dll")
`);
}

async function copyNotices(source, folder) {
  await mkdir(path.join(folder, "licenses"), { recursive: true });
  for (const [file, original] of Object.entries(licenseFiles)) await cp(path.join(source, original), path.join(folder, file));
  for (const [file, original] of Object.entries(ownLicenseFiles)) await cp(path.join(root, original), path.join(folder, file));
  for (const [file, header] of Object.entries(licenseHeaders)) {
    await writeFile(path.join(folder, file), firstComment(await readFile(path.join(source, header), "utf8")));
  }
  await cp(languagePatch, path.join(folder, patchNotice));
}

export function firstComment(text) {
  const [, comment] = text.match(/\/\*([\s\S]*?)\*\//) ?? [];
  assert(comment, "The license comment is missing");
  return `${comment.replace(/^[=*\s]+|[=*\s]+$/g, "")}\n`;
}

/** Without arguments the program prints version and options and ends with an error code. */
function readUsage(executable) {
  const { error, stderr } = spawnSync(executable, [], { encoding: "utf8", timeout: 15000 });
  if (error) throw error;
  return stderr;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await prepareAcemusicCpp();
  console.log(`Ready: ${acemusicCppFolder}`);
}

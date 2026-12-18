import { cp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { architecture, download, exists, files, hash, platform, root, run, target } from "./common.mjs";
import { relocateLinuxRuntime } from "./linux-runtime.mjs";
import { titleRecipe } from "./engine-recipes.mjs";

const pin = JSON.parse(await readFile(path.join(root, "models/title-model.json"), "utf8"));
export const titleFolder = path.join(root, "src-tauri/resources/engine/title");
const helpers = ["music-title", "music-vision"];
const executables = helpers.map(name => platform === "windows" ? name + ".exe" : name);
export async function verifyTitle(folder = titleFolder, checkRecipe = true) {
  const proof = JSON.parse(await readFile(path.join(folder, "TITLE_RUNTIME.json"), "utf8"));
  if (proof.revision !== pin.engine.revision || proof.platform !== platform || proof.arch !== architecture || executables.some(exe => !proof.files[exe])) throw Error("Desktop helper runtime target/revision mismatch");
  if (checkRecipe && proof.recipe !== await titleRecipe()) throw Error("Title build recipe changed");
  for (const [file, checksum] of Object.entries(proof.files)) {
    if (file.split("/").includes("..") || path.isAbsolute(file) || await hash(path.join(folder, file)) !== checksum) throw Error(`Title resource mismatch: ${file}`);
  }
  return proof;
}
export async function recordTitle(folder = titleFolder) {
  const sums = {};
  for (const file of await files(folder)) if (path.basename(file) !== "TITLE_RUNTIME.json") sums[path.relative(folder, file).split(path.sep).join("/")] = await hash(file);
  await writeFile(path.join(folder, "TITLE_RUNTIME.json"), JSON.stringify({ revision: pin.engine.revision, platform, arch: architecture, recipe: await titleRecipe(), files: sums }, null, 2) + "\n");
}
export async function prepareTitle() {
  try { await verifyTitle(); return; } catch { /* Build both helpers from the pinned llama.cpp revision. */ }
  const cache = path.join(root, ".cache/desktop/title", pin.engine.revision);
  const source = path.join(cache, "source"), build = path.join(cache, "build");
  await mkdir(cache, { recursive: true });
  const archive = path.join(cache, "source.tar.gz");
  await download(pin.engine.source_url, archive, pin.engine.sha256);
  if (!await exists(path.join(source, "CMakeLists.txt"))) {
    await mkdir(source, { recursive: true });
    await run(platform === "windows" ? "tar.exe" : "tar", ["-xf", archive, "-C", source, "--strip-components=1"]);
  }
  const options = ["-DCMAKE_BUILD_TYPE=Release", `-DLLAMA_SOURCE=${source}`, `-DSANDBOX_BRIDGE=${path.join(root, "scripts/desktop/engine-sandbox.mm")}`];
  if (platform === "macos") options.push(`-DCMAKE_OSX_ARCHITECTURES=${architecture === "arm64" ? "arm64" : "x86_64"}`, `-DCMAKE_OSX_DEPLOYMENT_TARGET=${target.minimumSystemVersion}`);
  await run("cmake", ["-S", path.join(root, "scripts/desktop/title-runtime"), "-B", build, ...options]);
  await run("cmake", ["--build", build, "--config", "Release", "--target", ...helpers, "--parallel", "2"]);
  await rm(titleFolder, { recursive: true, force: true }); await mkdir(titleFolder, { recursive: true });
  for (const exe of executables) {
    await cp(path.join(build, "bin", exe), path.join(titleFolder, exe));
    if (platform === "macos") await run("codesign", ["--force", "--sign", "-", path.join(titleFolder, exe)]);
  }
  await cp(path.join(source, "LICENSE"), path.join(titleFolder, "LICENSE-llama.cpp"));
  await cp(path.join(source, "licenses/LICENSE-jsonhpp"), path.join(titleFolder, "LICENSE-nlohmann-json.txt"));
  await cp(path.join(source, "vendor/hash/xxhash/LICENSE"), path.join(titleFolder, "LICENSE-xxHash.txt"));
  await cp(path.join(source, "vendor/hash/rotate-bits/LICENSE.md"), path.join(titleFolder, "LICENSE-rotate-bits.md"));
  if (platform === "linux") await relocateLinuxRuntime(path.dirname(titleFolder), titleFolder);
  await recordTitle(); await verifyTitle();
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await prepareTitle();

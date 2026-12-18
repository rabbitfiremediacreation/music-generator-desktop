import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cp, mkdir, readdir, rename, rm } from "node:fs/promises";
import path from "node:path";
import { download, executableName, files, platform, root, run } from "./common.mjs";
import { copyWindowsCrt } from "./windows-crt.mjs";

const release = "https://github.com/astral-sh/python-build-standalone/releases/download/20260825";
const windows = {
  archive: "cpython-3.12.14+20260825-x86_64-pc-windows-msvc-install_only_stripped.tar.gz",
  sha256: "8e6aad12ef6fc9685e67ce66253f8f72d6e8fa02cb7187e5850bd4db5ecd9e2a",
  python: "python.exe",
  library: "Lib",
  requirements: "requirements-windows-x64.txt",
  indexes: [],
  unused: ["python.exe", "pythonw.exe", "Scripts", "include", "libs", "tcl"],
};
const linux = {
  archive: "cpython-3.12.14+20260825-x86_64-unknown-linux-gnu-install_only_stripped.tar.gz",
  sha256: "7ce4a71285d913955a76053cc7605ea96da8ecada54dba9cf395245961816421",
  python: "bin/python3.12",
  library: "lib/python3.12",
  requirements: "requirements-linux-x64.txt",
  indexes: ["--extra-index-url", "https://download.pytorch.org/whl/cpu"],
  unused: ["bin", "include", "share", "lib/pkgconfig"],
};
const resources = path.join(root, "src-tauri/resources/text2midi");

/** Bundle Text2midi with its own CPython, which runs as the renamed text2midi-runner. */
export async function preparePortableText2midi(engineFolder, cache) {
  const runtime = platform === "windows" ? windows : linux;
  const archive = path.join(cache, runtime.archive);
  await download(`${release}/${encodeURIComponent(runtime.archive)}`, archive, runtime.sha256);
  const folder = path.join(engineFolder, "text2midi");
  await rm(folder, { recursive: true, force: true });
  await mkdir(folder, { recursive: true });
  await run(platform === "windows" ? "tar.exe" : "tar", ["-xf", archive, "-C", folder, "--strip-components=1"]);

  const packages = path.join(folder, runtime.library, "site-packages");
  await installPackages(path.join(folder, runtime.python), runtime);
  for (const name of ["text2midi.py", "vocab_remi.json", "LICENSE.upstream", "LICENSE.vocab", "NOTICE"]) {
    await cp(path.join(resources, name), path.join(folder, name));
  }
  await cp(path.join(resources, "decoder.py"), path.join(packages, "decoder.py"));

  const runner = path.join(folder, executableName("text2midi-runner"));
  // CPython finds its library relative to the executable, also under the new name.
  await rename(path.join(folder, runtime.python), runner);
  if (platform === "windows") await copyWindowsCrt(folder);
  else await run("patchelf", ["--set-rpath", "$ORIGIN/lib", runner]);
  await removeUnusedFiles(folder, path.join(folder, runtime.library), packages, runtime.unused);
  verifyPortableText2midi(folder);
}

async function installPackages(python, { requirements, indexes }) {
  const pip = ["-I", "-B", "-m", "pip", "--isolated", "--disable-pip-version-check"];
  await run(python, [
    ...pip, "install", "--no-cache-dir", "--no-compile", "--no-deps", "--only-binary=:all:", "--require-hashes",
    "--index-url", "https://pypi.org/simple", ...indexes,
    "--requirement", path.join(root, "scripts/desktop/text2midi-runtime", requirements),
  ]);
  await run(python, [...pip, "check"]);
}

/** Drop build inputs, tests and tools, which also shortens the deepest Windows paths. */
async function removeUnusedFiles(folder, library, packages, unused) {
  const torch = path.join(packages, "torch");
  const remove = target => rm(target, { recursive: true, force: true });
  for (const name of unused) await remove(path.join(folder, name));
  for (const name of ["ensurepip", "idlelib", "test", "tkinter", "turtledemo"]) await remove(path.join(library, name));
  for (const name of await readdir(packages)) if (/^pip(-|$)/.test(name)) await remove(path.join(packages, name));
  for (const name of ["include", "share", "test"]) await remove(path.join(torch, name));
  // PyTorch checks on import that its shared-memory manager exists.
  for (const name of await readdir(path.join(torch, "bin")).catch(() => [])) {
    if (!name.startsWith("torch_shm_manager")) await remove(path.join(torch, "bin", name));
  }
  for (const file of await files(torch)) if (file.endsWith(".lib")) await remove(file);
}

/** Import every dependency and load the bundled vocabulary without a model. */
export function verifyPortableText2midi(folder) {
  const runner = path.join(folder, executableName("text2midi-runner"));
  const output = execFileSync(runner, ["-I", "-B", "-X", "utf8", path.join(folder, "text2midi.py"), "--self-test"], {
    cwd: folder, encoding: "utf8", timeout: 300000,
  });
  assert.equal(output.trim(), "text2midi-runner/1", "The Text2midi runtime failed its self-test");
}

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cp, mkdir, mkdtemp, readFile, readdir, rename, rm, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import sources from "./flash-runtime/sources.json" with { type: "json" };
import { download, files, isAppleSilicon, root, run, target } from "./native-build.mjs";
import { collectNotices } from "./flash-mlx-notices.mjs";
import { pluginLinkerFlags, prepareArm64MachO, probeMacPlugin } from "./macos-plugin.mjs";

const cache = path.join(root, ".cache/desktop/flash-runtime");
const directory = path.join(root, "scripts/desktop/flash-runtime");
const sandbox = path.join(root, "scripts/desktop/engine-sandbox.mm");
const compiler = ["-std=c++17", "-O2", "-arch", "arm64", `-mmacosx-version-min=${target.minimumSystemVersion}`];
const library = "lib/python3.13";
const packages = `${library}/site-packages`;

/** Dependencies the engine never loads; they carry FFmpeg, PortAudio and Arrow with duties of their own. */
const unused = ["datasets", "mlx-audio", "opencv-python", "pandas", "pyarrow", "sounddevice"];
/** Parts of Python and SciPy without a use here. scipy.odr is the only user of the GPL Fortran runtime. */
const removed = ["bin", "include", "share", "macos26/bin", "lib/pkgconfig", "lib/itcl*", "lib/tcl*", "lib/tk*", "lib/libtcl*", "lib/libtk*", "lib/thread*",
  ...["config-*", "ensurepip", "idlelib", "tkinter", "turtledemo", "turtle.py", "lib-dynload/_tkinter*"].map(name => `${library}/${name}`),
  ...["bin", "pip", "pip-*", "scipy/odr", "scipy/.dylibs"].map(name => `${packages}/${name}`)];

const archive = name => path.join(cache, name.replaceAll("/", "-"));

async function extract(name, destination, ...options) {
  await mkdir(destination, { recursive: true });
  await run("tar", ["-xf", archive(name), "-C", destination, "--strip-components=1", ...options]);
  return destination;
}

/** Delete entries whose last path segment may end in a wildcard. */
async function removeEntries(folder, patterns) {
  for (const pattern of patterns) {
    const parent = path.join(folder, path.dirname(pattern)), name = path.basename(pattern), prefix = name.replace(/\*$/, "");
    const entries = (await readdir(parent)).filter(entry => name.endsWith("*") ? entry.startsWith(prefix) : entry === name);
    await Promise.all(entries.map(entry => rm(path.join(parent, entry), { recursive: true, force: true })));
  }
}

/** Install the publisher's locked packages, and MLX once more in its build for macOS 26. */
async function installPackages(source, python, uv, work) {
  const tool = (args, options) => run(uv, ["--no-config", "--cache-dir", path.join(cache, "uv-cache"), ...args], options);
  const requirements = path.join(work, "requirements.txt"), mlx = path.join(work, "mlx.txt");
  await tool(["export", "--frozen", "--no-dev", "--extra", "mlx", "--no-emit-project", "--no-header", "--quiet",
    ...unused.flatMap(name => ["--prune", name]), "--python", path.join(python, "bin/python3.13"), "--output-file", requirements], { cwd: source });
  const locked = (await readFile(requirements, "utf8")).split(/\n(?=\S)/);
  await writeFile(mlx, locked.filter(entry => /^mlx(-metal)?==/.test(entry)).join("\n"));
  const install = (file, folder, deployment) => tool(["pip", "install", "--python", path.join(python, "bin/python3.13"),
    "--python-platform", "aarch64-apple-darwin", "--target", path.join(python, folder), "--require-hashes", "--no-deps", "--no-build",
    "--link-mode", "copy", "-r", file], { env: { ...process.env, MACOSX_DEPLOYMENT_TARGET: deployment } });
  await install(requirements, packages, target.minimumSystemVersion);
  await install(mlx, "macos26", "26.0");
  await cp(path.join(source, "acemusic"), path.join(python, packages, "acemusic"), { recursive: true });
}

/** The publisher's service from unchanged source, linked as a plug-in of the sandboxed helper, without paths of the build host. */
async function buildService(source, work, plugin) {
  const env = { ...process.env, MACOSX_DEPLOYMENT_TARGET: target.minimumSystemVersion, RUSTFLAGS: `--remap-path-prefix=${homedir()}=/build` };
  const objects = [path.join(directory, "service-plugin.cpp"), sandbox].map(file => [file, path.join(work, `${path.basename(file)}.o`)]);
  for (const [file, object] of objects) await run("clang++", [...compiler, "-c", file, "-o", object]);
  const link = [...objects.map(([, object]) => object), "-framework", "Foundation", "-lc++", ...pluginLinkerFlags];
  await run("cargo", ["rustc", "--release", "--locked", "-p", "acemusic", "--bin", "acemusic", "--target-dir", path.join(work, "target"),
    "--", ...link.flatMap(flag => ["-C", `link-arg=${flag}`])], { cwd: source, env });
  await cp(path.join(work, "target/release/acemusic"), plugin);
  await run("strip", ["-x", plugin]);
  await run("install_name_tool", ["-id", "@rpath/flash-service", plugin]);
}

async function buildPython(python, plugin) {
  const shared = path.join(python, "lib/libpython3.13.dylib");
  await run("install_name_tool", ["-id", "@rpath/libpython3.13.dylib", shared]);
  await run("clang++", [...compiler, "-I", path.join(python, "include/python3.13"), path.join(directory, "python-plugin.cpp"), sandbox, shared,
    "-framework", "Foundation", ...pluginLinkerFlags, "-Wl,-rpath,@loader_path/python/lib",
    "-Wl,-install_name,@rpath/flash-python", "-o", plugin]);
}

/** License texts the wheels do not bring along, and the sources the LGPL asks for. */
async function collectLicenses(source, licenses) {
  for (const name of Object.keys(sources.licenses)) {
    await mkdir(path.dirname(path.join(licenses, name)), { recursive: true });
    await cp(archive(name), path.join(licenses, name));
  }
  await cp(path.join(directory, "LIBSNDFILE.md"), path.join(licenses, "libsndfile/README.md"));
  await extract("python-licenses", path.join(licenses, "python"), "--strip-components=2", "python/licenses");
  for (const name of ["step-examples.LICENSE", "vendor/abcjs.LICENSE.md"]) await cp(path.join(source, "src/web", name), path.join(licenses, "web", path.basename(name)));
  const metadata = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", "aarch64-apple-darwin",
    "--manifest-path", path.join(source, "src/crates/acemusic/Cargo.toml")], { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 }));
  await writeFile(path.join(licenses, "service-crates.txt"), await collectNotices(metadata, []));
  await cp(path.join(source, "LICENSE"), path.join(licenses, "acemusic-LICENSE.txt"));
}

/** Package the publisher's runtime for App Sandbox. It contains no model files; see docs/ace-music-flash.md. */
export async function prepareFlashRuntime(engine) {
  assert(isAppleSilicon(), "The packaged Flash runtime requires Apple Silicon");
  await mkdir(cache, { recursive: true });
  await Promise.all(Object.entries({ ...sources.build, ...sources.licenses }).map(([name, { url, sha256 }]) => download(url, archive(name), sha256)));
  const work = await mkdtemp(path.join(cache, "build-"));
  try {
    const folder = path.join(work, "flash-runtime"), python = path.join(folder, "python");
    await extract("python", python);
    const source = await extract("acemusic", path.join(work, "source"));
    const uv = path.join(await extract("uv", path.join(work, "uv")), "uv");
    await installPackages(source, python, uv, work);
    await buildPython(python, path.join(folder, "flash-python"));
    await buildService(source, work, path.join(folder, "flash-service"));
    await collectLicenses(source, path.join(folder, "licenses"));
    await cp(path.join(directory, "self_test.py"), path.join(folder, "self_test.py"));
    await removeEntries(python, removed);
    for (const file of await files(folder)) await prepareArm64MachO(file);
    await verifyFlashRuntime(work);
    await rm(path.join(engine, "flash-runtime"), { recursive: true, force: true });
    await mkdir(engine, { recursive: true });
    await rename(folder, path.join(engine, "flash-runtime"));
  } finally {
    await rm(work, { recursive: true, force: true });
  }
}

/** Check the signatures and that both plug-ins start; the sandbox probe repeats that in the signed app. */
export async function verifyFlashRuntime(engine) {
  const folder = path.join(engine, "flash-runtime");
  for (const [plugin, args, expected] of [
    ["flash-service", ["--version"], /^acemusic 0\.3\.2 /],
    ["flash-python", [path.join(folder, "self_test.py")], /^flash-python\/1$/],
  ]) {
    const file = path.join(folder, plugin);
    execFileSync("codesign", ["--verify", "--strict", file]);
    const probe = await probeMacPlugin(file, args, { timeout: 120_000 });
    assert.match(probe.stdout.trim(), expected, probe.stderr);
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await prepareFlashRuntime(process.argv[2] ? path.resolve(process.argv[2]) : path.join(root, "src-tauri/resources/engine"));
}

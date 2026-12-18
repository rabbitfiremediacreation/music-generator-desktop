import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import pin from "../../models/yue2-runtime.json" with { type: "json" };
import { executableName, files, platform, root, run, shipsNativeEngines } from "./common.mjs";
import { checkoutRevision } from "./git-checkout.mjs";
import { buildYue2Plugins, probeYue2Plugin } from "./yue2-macos.mjs";
import { buildYue2Programs } from "./yue2-vulkan.mjs";

const runners = [pin.executable, pin.planner];

export async function prepareYue2(engine, work) {
  const source = path.join(work, "yue2-cpp");
  const build = path.join(work, "yue2-build");
  await checkoutRevision(source, pin.repository, pin.revision);
  await run("git", ["submodule", "update", "--init", "--depth", "1", "ggml"], { cwd: source });
  const ggml = execFileSync("git", ["rev-parse", "HEAD"], { cwd: path.join(source, "ggml"), encoding: "utf8" }).trim();
  assert.equal(ggml, pin.ggml_revision, "YuE2 GGML revision mismatch");

  const programs = runners.map(runner => path.basename(runner));
  if (platform === "macos") await buildYue2Plugins(source, build, programs);
  else await buildYue2Programs(source, build, programs);

  // GGML scans the executable and working directories even in a static build.
  await mkdir(path.dirname(path.join(engine, pin.executable)), { recursive: true });
  const built = await files(build);
  for (const runner of runners) {
    const name = executableName(path.basename(runner));
    const program = built.find(file => path.basename(file) === name);
    assert(program, `The YuE2 build did not produce ${name}`);
    await cp(program, path.join(engine, executableName(runner)));
  }
  await cp(path.join(source, "LICENSE"), path.join(engine, "LICENSE-yue2.cpp"));
  await cp(path.join(source, "ggml/LICENSE"), path.join(engine, "LICENSE-yue2-ggml"));
  const yyjson = await readFile(path.join(source, "vendor/yyjson/yyjson.h"), "utf8");
  const notice = yyjson.match(/^\/\*[\s\S]+?\*\//)?.[0];
  assert(notice?.includes("Copyright"), "YuE2 yyjson license header is missing");
  await writeFile(path.join(engine, "LICENSE-yue2-yyjson"), `${notice}\n`);
  await verifyYue2Binary(engine);
}

// Upstream prints its build ID and CLI syntax to stderr, with status 1 on --help.
export async function verifyYue2Binary(engine) {
  await verifyRunner(path.join(engine, executableName(pin.executable)), ["--model", "--vae", "--request", "--out"]);
  await verifyRunner(path.join(engine, executableName(pin.planner)), ["--model", "--request", "--out"]);
}

async function verifyRunner(executable, arguments_) {
  const result = platform === "macos"
    ? await probeYue2Plugin(executable)
    : spawnSync(executable, ["--help"], { encoding: "utf8", timeout: 15000 });
  assert.equal(result.status, 1, `YuE2 runner did not print its CLI contract: ${result.error || result.signal || result.stderr}`);
  assert(result.stderr.startsWith(`yue2.cpp ${pin.revision.slice(0, 7)}`), "YuE2 runner revision mismatch");
  for (const arg of arguments_) assert(result.stderr.includes(arg), `YuE2 runner lacks ${arg}`);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  assert(shipsNativeEngines(), "YuE2 runner target is unavailable");
  const work = await mkdtemp(path.join(tmpdir(), "music-yue2-"));
  const engine = process.argv[2] ? path.resolve(process.argv[2]) : path.join(root, "src-tauri/resources/engine");
  try { await prepareYue2(engine, work); } finally { await rm(work, { recursive: true, force: true }); }
}

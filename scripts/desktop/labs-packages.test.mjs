import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { load } from "js-yaml";
import { root } from "./common.mjs";
import { packagedLabsEngines, verifyLabsFolder } from "./labs-packages.mjs";

const names = (tag, platform) => packagedLabsEngines(tag, platform).map(({ name }) => name);

test("Stable, Daily and local packages contain no Labs engine", () => {
  for (const platform of ["windows", "linux", "macos"]) {
    for (const tag of [undefined, "", "daily-45", "v0.5.0"]) assert.deepEqual(names(tag, platform), [], `${platform} ${tag}`);
  }
  assert.deepEqual(names("develop-23", "windows"), ["flash-vulkan", "acemusic-cpp"]);
  assert.deepEqual(names("develop-23", "linux"), ["acemusic-cpp"]);
  assert.deepEqual(names("develop-23", "macos"), []);
});

test("nothing else may lie beside the packaged engines", async t => {
  const folder = await mkdtemp(path.join(tmpdir(), "labs-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const checked = [];
  const expected = [{ name: "engine", verify: async file => checked.push(path.basename(file)) }];
  await mkdir(path.join(folder, "engine"));
  await verifyLabsFolder(folder, expected);
  assert.deepEqual(checked, ["engine"]);
  await writeFile(path.join(folder, "extra.txt"), "");
  await assert.rejects(verifyLabsFolder(folder, expected), /Unexpected Labs inventory/);
  await rm(path.join(folder, "extra.txt"));
  await mkdir(path.join(folder, "other-engine"));
  await assert.rejects(verifyLabsFolder(folder, expected), /Unexpected Labs inventory/);
});

test("the workflow builds each engine where it is packaged and keeps it out of other builds", async () => {
  const { jobs } = load(await readFile(path.join(root, ".github/workflows/desktop.yml"), "utf8"));
  const steps = Object.entries(jobs).flatMap(([job, { steps = [] }]) => steps.map(step => ({ job, ...step })));
  const builds = steps.filter(({ run }) => /prepare-(flash-vulkan|acemusic-cpp)\.mjs$/.test(run)).map(step => [step.job, step.run, step.if]);
  assert.deepEqual(builds, [
    ["build", "node scripts/desktop/prepare-flash-vulkan.mjs", "steps.labs.outputs.flash_vulkan == 'true'"],
    ["build", "node scripts/desktop/prepare-acemusic-cpp.mjs", "steps.labs.outputs.acemusic_cpp == 'true'"],
  ]);
  const decision = steps.find(({ id }) => id === "labs");
  assert.equal(decision.if, "runner.os != 'macOS' && (env.UPDATE_STREAM == 'develop' || github.event_name == 'pull_request')");
  assert.match(decision.run, /"\$RUNNER_OS" == Windows \]\] && needs_build models\/flash-vulkan-runtime\.json/);
});

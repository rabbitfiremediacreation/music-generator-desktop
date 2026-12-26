import { test } from "node:test";
import assert from "node:assert/strict";
import { appendFile, cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { pathToFileURL } from "node:url";
import { manifest, recordHashes, root } from "./common.mjs";
import { componentRecipes } from "./engine-recipes.mjs";
import { removeChangedComponents, reusableComponents } from "./engine-components.mjs";
import { desktopTarget } from "./targets.mjs";
import { recordTitle, verifyTitle } from "./prepare-title.mjs";

const cuda = desktopTarget("linux", "x64", "cuda");

test("the desktop helpers must include both title and scene analysis executables", async t => {
  const folder = await mkdtemp(path.join(tmpdir(), "desktop-helpers-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const extension = process.platform === "win32" ? ".exe" : "";
  await writeFile(path.join(folder, "music-title" + extension), "title");
  await recordTitle(folder);
  await assert.rejects(verifyTitle(folder), /runtime/i);
  await writeFile(path.join(folder, "music-vision" + extension), "vision");
  await recordTitle(folder);
  await verifyTitle(folder);
});

test("changing CUDA compilation flags invalidates only ACE-Step", async () => {
  const recipes = await componentRecipes(cuda);
  const changed = await componentRecipes({ ...cuda, cmake: [...cuda.cmake, "-DGGML_CUDA_F16=ON"] });
  assert.notEqual(changed["ace-step"], recipes["ace-step"]);
  assert.deepEqual(changed, { ...recipes, "ace-step": changed["ace-step"] });
  assert.deepEqual(Object.keys(recipes).sort(), ["ace-step", "audio-cpp", "pytorch", "title", "yue2"]);
});

test("the Flash runtimes are built only on request and only for Apple Silicon", async t => {
  const previous = process.env.MUSIC_GENERATOR_FLASH;
  t.after(() => {
    if (previous === undefined) delete process.env.MUSIC_GENERATOR_FLASH;
    else process.env.MUSIC_GENERATOR_FLASH = previous;
  });
  const mac = desktopTarget("macos", "arm64");
  delete process.env.MUSIC_GENERATOR_FLASH;
  const standard = await componentRecipes(mac);
  assert.equal(standard["flash-mlx"], undefined);
  process.env.MUSIC_GENERATOR_FLASH = "1";
  const { "flash-mlx": native, "flash-runtime": official, ...others } = await componentRecipes(mac);
  for (const recipe of [native, official]) assert.match(recipe, /^[0-9a-f]{64}$/);
  assert.deepEqual(others, standard);
  for (const build of [cuda, desktopTarget("windows", "x64")]) {
    const recipes = await componentRecipes(build);
    assert.equal(recipes["flash-mlx"] ?? recipes["flash-runtime"], undefined);
  }
});

test("source edits invalidate exactly their own components", async t => {
  const checkout = await mkdtemp(path.join(tmpdir(), "engine-recipes-"));
  t.after(() => rm(checkout, { recursive: true, force: true }));
  for (const input of ["models", "scripts/desktop", "src-tauri/resources/text2midi"]) {
    await cp(path.join(root, input), path.join(checkout, input), { recursive: true });
  }
  for (const crate of ["ace-step-mlx", "flash-mlx/mlx", "training-kit"]) {
    await cp(path.join(root, "engines", crate), path.join(checkout, "engines", crate),
      { recursive: true, filter: file => path.basename(file) !== "target" });
  }
  const { componentRecipes: recipes } = await import(pathToFileURL(path.join(checkout, "scripts/desktop/engine-recipes.mjs")));
  const mac = desktopTarget("macos", "arm64");
  const before = await recipes(mac);
  const cudaBefore = await recipes(cuda);
  await appendFile(path.join(checkout, "scripts/desktop/stems-runtime/runner.py"), "\n# changed\n");
  const stems = await recipes(mac);
  assert.notEqual(stems.pytorch, before.pytorch);
  assert.deepEqual(stems, { ...before, pytorch: stems.pytorch });
  assert.deepEqual(await recipes(cuda), cudaBefore);
  await appendFile(path.join(checkout, "scripts/desktop/title-runtime/title.cpp"), "\n// changed\n");
  const title = await recipes(cuda);
  assert.notEqual(title.title, cudaBefore.title);
  assert.equal(title["ace-step"], cudaBefore["ace-step"]);
  const windows = desktopTarget("windows", "x64");
  const windowsBefore = await recipes(windows);
  for (const file of ["patches/acestep-adapter-dequantize.patch", "engine-adapter-test.cpp"]) {
    const [macBefore, linuxBefore] = [await recipes(mac), await recipes(cuda)];
    await appendFile(path.join(checkout, "scripts/desktop", file), "\n// changed\n");
    const [macAfter, linuxAfter] = [await recipes(mac), await recipes(cuda)];
    assert.notEqual(macAfter["ace-step"], macBefore["ace-step"], file);
    assert.notEqual(linuxAfter["ace-step"], linuxBefore["ace-step"], file);
    assert.deepEqual(macAfter, { ...macBefore, "ace-step": macAfter["ace-step"] });
    assert.deepEqual(linuxAfter, { ...linuxBefore, "ace-step": linuxAfter["ace-step"] });
  }
  assert.deepEqual(await recipes(windows), windowsBefore);
});

test("a partial restore keeps the CUDA binary and removes the stale title helper", async t => {
  const folder = await mkdtemp(path.join(tmpdir(), "partial-cuda-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const components = await componentRecipes(cuda);
  const metadata = { ...cuda, max_inference_steps: manifest.engines.linux.max_inference_steps, components };
  await mkdir(path.join(folder, "title"));
  await writeFile(path.join(folder, "ace-server"), "compiled ACE");
  await writeFile(path.join(folder, "title/music-title"), "compiled title helper");
  await recordHashes(folder, metadata);
  const previous = JSON.parse(await readFile(path.join(folder, "VERSION.desktop.json"), "utf8"));
  const keep = recipes => reusableComponents(folder, recipes, previous, cuda);
  assert.deepEqual(await keep(components), new Set(["ace-step", "title"]));
  const stale = await keep({ ...components, title: "changed" });
  assert.deepEqual(stale, new Set(["ace-step"]));
  await removeChangedComponents(folder, stale);
  await assert.rejects(readFile(path.join(folder, "title/music-title")), { code: "ENOENT" });
  assert.equal(await readFile(path.join(folder, "ace-server"), "utf8"), "compiled ACE");
  assert.deepEqual(await keep(components), stale);
  await writeFile(path.join(folder, "untracked.so"), "extra library");
  assert.deepEqual(await keep(components), new Set());
  await rm(path.join(folder, "untracked.so"));
  await writeFile(path.join(folder, "ace-server"), "damaged");
  assert.deepEqual(await keep(components), new Set());
});

test("the trainer is built for Apple Silicon only and ships inside the app", async () => {
  const { training, ...others } = await componentRecipes(desktopTarget("macos", "arm64"));
  assert.match(training, /^[0-9a-f]{64}$/);
  assert(others["ace-step"]);
  for (const build of [cuda, desktopTarget("windows", "x64")]) {
    assert.equal((await componentRecipes(build)).training, undefined);
  }
});

test("a PyTorch recipe change preserves the other Apple Silicon engines", async t => {
  const build = desktopTarget("macos", "arm64");
  const folder = await mkdtemp(path.join(tmpdir(), "partial-engines-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  for (const name of ["ace-server", "mimetic-synth", "pytorch/library", "text2midi/runner",
    "LICENSE-yue2.cpp", "yue2/yue-plan", "providers/audio.cpp/audiocpp_cli", "title/music-title", "training/ace-step/trainer"]) {
    const file = path.join(folder, name);
    await mkdir(path.dirname(file), { recursive: true });
    await writeFile(file, "built");
  }
  const recipes = await componentRecipes(build);
  await recordHashes(folder, { ...build, max_inference_steps: manifest.engines.macos.max_inference_steps, components: recipes });
  const previous = JSON.parse(await readFile(path.join(folder, "VERSION.desktop.json"), "utf8"));
  const keep = await reusableComponents(folder, { ...recipes, pytorch: "updated" }, previous, build);
  assert.deepEqual(keep, new Set(["ace-step", "audio-cpp", "title", "training", "yue2"]));
  await removeChangedComponents(folder, keep);
  for (const file of ["mimetic-synth", "pytorch/library", "text2midi/runner"]) {
    await assert.rejects(readFile(path.join(folder, file)), { code: "ENOENT" });
  }
  assert.deepEqual(await reusableComponents(folder, recipes, { ...previous, components: undefined }, build), new Set());
});

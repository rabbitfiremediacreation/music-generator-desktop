import { createHash } from "node:crypto";
import path from "node:path";
import catalog from "../../models/catalog.json" with { type: "json" };
import titlePin from "../../models/title-model.json" with { type: "json" };
import { files, hash, isAppleSilicon, manifest, root, shipsNativeEngines, target } from "./native-build.mjs";

const scripts = (...names) => names.map(name => `scripts/desktop/${name}`);
const sandbox = "scripts/desktop/engine-sandbox.mm";
const plugin = scripts("macos-plugin.mjs", "macos-plugin-probe.cpp");
const text2midi = ["text2midi.py", "decoder.py", "vocab_remi.json", "LICENSE.upstream", "LICENSE.vocab", "NOTICE"]
  .map(name => `src-tauri/resources/text2midi/${name}`);
const magentaRevision = catalog.profiles.find(profile => profile.selection.provider === "magenta-realtime-2").runtime.revision;

/** Both plug-ins with MLX use the same MLX. */
const mlxPlugin = [sandbox, ...plugin, ...scripts("mlx-plugin.mjs", "flash-mlx-notices.mjs", "flash-mlx-source.mjs"),
  ...["toolchain.cmake", "mlx-c-0.7.0.patch"].map(name => `engines/flash-mlx/mlx/${name}`)];
const mlxCrate = name => ["Cargo.toml", "Cargo.lock", "build.rs", ".cargo/config.toml", "LICENSE"].map(file => `engines/${name}/${file}`);

/** Both runtimes for ACE Music v1 Flash, the publisher's and the native one, are only built on request. */
export const shipsFlash = (build = target) => isAppleSilicon(build) && process.env.MUSIC_GENERATOR_FLASH === "1";

async function tree(directory) {
  return (await files(path.join(root, directory))).map(file => path.relative(root, file).split(path.sep).join("/"));
}

async function fingerprint(settings, inputs) {
  const digest = createHash("sha256").update(JSON.stringify(settings));
  for (const file of [...inputs, "scripts/desktop/native-build.mjs"].sort()) digest.update(JSON.stringify([file, await hash(path.join(root, file))]));
  return digest.digest("hex");
}

export async function titleRecipe({ platform, arch, minimumSystemVersion } = target) {
  const title = [...scripts("prepare-title.mjs"), ...await tree("scripts/desktop/title-runtime")];
  if (platform === "macos") title.push(sandbox);
  if (platform === "linux") title.push(...scripts("linux-runtime.mjs"));
  return fingerprint({ platform, arch, minimumSystemVersion, engine: titlePin.engine }, title);
}

// Hash the evaluated target flags so another backend's settings cannot invalidate this one.
export async function componentRecipes(build = target) {
  const { platform, arch, backend, cmake, minimumSystemVersion } = build;
  const host = { platform, arch, minimumSystemVersion };
  const source = manifest.engines[platform];
  const ace = scripts("prepare-ace.mjs", "engine-source.mjs", "engine-contract.mjs",
    "engine-generation-limits.h", "engine-registry-test.cpp", "registry-contract.mjs",
    "patches/acestep-title-registry.patch", `patches/${source.iterations_patch || "acestep-iterations.patch"}`);
  if (platform !== "windows") ace.push(...scripts("patches/acestep-adapter-dequantize.patch", "engine-adapter-test.cpp"));
  if (platform === "macos") ace.push(sandbox, ...scripts("ace-server-macos-main.cpp",
    "patches/acestep-macos-compat.patch", "patches/acestep-macos-plugin.patch"));
  if (platform === "windows") ace.push(...scripts("windows-crt.mjs", "prepare-windows-engine.mjs", "windows-ggml-imports.cmake",
    "patches/acestep-windows-unicode.patch", "engine-windows-paths.h", "engine-windows-cli.cpp",
    "engine-windows-paths-test.cpp", "windows-unicode.mjs"));
  if (platform === "linux") ace.push(...scripts("linux-runtime.mjs"));
  if (backend === "vulkan") ace.push(...scripts("prepare-vulkan.sh"));
  if (backend === "cuda") ace.push("models/cuda-linux.json", ...scripts("prepare-cuda.mjs"));
  const recipes = {
    "ace-step": await fingerprint({ ...host, backend, cmake, source, registryTitle: titlePin.model.file }, ace),
    title: await titleRecipe(build),
  };
  if (shipsNativeEngines(build)) {
    const toolchain = [sandbox, ...plugin, ...scripts("git-checkout.mjs", "prepare-vulkan.sh", "windows-utf8.manifest")];
    recipes.yue2 = await fingerprint(host, ["models/yue2-runtime.json", ...toolchain,
      ...scripts("prepare-yue2.mjs", "yue2-macos.mjs", "yue2-vulkan.mjs", "macos-plugin-main.cpp")]);
    recipes["audio-cpp"] = await fingerprint(host, ["models/audio-cpp-runtime.json", ...toolchain,
      ...scripts("audio-cpp-sdk.mjs", "prepare-audio-cpp.mjs", "prepare-audio-cpp-soxr.mjs", "audio-cpp-launcher.cpp",
        "audio-cpp-resampler.h", "audio-cpp-wav.h"), ...await tree("scripts/desktop/audio-cpp-runtime")]);
  }
  if (platform !== "macos") recipes.pytorch = await fingerprint(host, [...text2midi,
    ...scripts("prepare-portable-text2midi.mjs", "windows-crt.mjs", `text2midi-runtime/requirements-${platform}-x64.txt`)]);
  if (isAppleSilicon(build)) recipes.pytorch = await fingerprint(host, [sandbox, ...plugin,
    ...scripts("prepare-pytorch.mjs", "prepare-stems.mjs", "prepare-text2midi.mjs", "embedded-python-plugin.cpp"),
    ...await tree("scripts/desktop/mimetic-runtime"), ...await tree("scripts/desktop/stems-runtime"),
    ...text2midi]);
  if (isAppleSilicon(build)) recipes.training = await fingerprint(host, [...mlxPlugin, ...scripts("prepare-training.mjs"),
    ...mlxCrate("ace-step-mlx"), ...await tree("engines/ace-step-mlx/src"),
    "engines/training-kit/Cargo.toml", ...await tree("engines/training-kit/src")]);
  if (isAppleSilicon(build) && process.env.MUSIC_GENERATOR_MAGENTA === "1") {
    recipes.magenta = await fingerprint({ ...host, revision: magentaRevision },
      [sandbox, ...scripts("prepare-magenta.mjs"), ...await tree("scripts/desktop/magenta-runtime")]);
  }
  if (shipsFlash(build)) {
    recipes["flash-mlx"] = await fingerprint(host, [...mlxPlugin, ...scripts("prepare-flash-mlx.mjs"),
      ...mlxCrate("flash-mlx"), "engines/flash-mlx/NOTICE", ...await tree("engines/flash-mlx/src")]);
    recipes["flash-runtime"] = await fingerprint(host, [sandbox, ...plugin, ...scripts("prepare-flash-runtime.mjs", "flash-mlx-notices.mjs"),
      ...await tree("scripts/desktop/flash-runtime")]);
  }
  return recipes;
}

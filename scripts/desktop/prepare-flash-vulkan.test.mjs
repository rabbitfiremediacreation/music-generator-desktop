import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import pin from "../../models/flash-vulkan-runtime.json" with { type: "json" };
import { recordHashes } from "./common.mjs";
import { packagesFlashVulkan, verifyFlashVulkan } from "./prepare-flash-vulkan.mjs";

const model = { revision: "24af681c6be59f85cca8213a898de2e0b854ea04" };
const contract = { engine: "ace-music-flash", vulkan_compiled: true, model, operations: { generate_audio: { language_models: ["lm", "lm-int8", "lm-int4"] } } };

async function engineFolder(t, omitted) {
  const labs = await mkdtemp(path.join(tmpdir(), "labs-"));
  t.after(() => rm(labs, { recursive: true, force: true }));
  const folder = path.join(labs, "flash-vulkan");
  await mkdir(path.join(folder, "licenses"), { recursive: true });
  for (const file of ["one-ace-flash", "LICENSE", "NOTICE", "licenses/llama.cpp.LICENSE", "licenses/acestep.cpp.LICENSE", "licenses/LICENSE-jsonhpp"]) {
    if (file !== omitted) await writeFile(path.join(folder, file), file);
  }
  await recordHashes(folder, { revision: pin.revision });
  return folder;
}

test("only the Windows package of the Develop stream contains the Labs engine", () => {
  assert.equal(packagesFlashVulkan("develop-23", "windows"), true);
  for (const tag of [undefined, "", "daily-45", "v0.5.0", "develop-test"]) {
    assert.equal(packagesFlashVulkan(tag, "windows"), false, String(tag));
  }
  for (const platform of ["macos", "linux"]) assert.equal(packagesFlashVulkan("develop-23", platform), false);
});

test("the Labs engine needs its pinned revision, licenses, checksums and model contract", async t => {
  const folder = await engineFolder(t);
  await verifyFlashVulkan(folder, () => contract);
  await assert.rejects(verifyFlashVulkan(folder, () => ({ ...contract, vulkan_compiled: false })), /without Vulkan/);
  await assert.rejects(verifyFlashVulkan(folder, () => ({ ...contract, model: { revision: "other" } })), /different model files/);
  await assert.rejects(verifyFlashVulkan(folder, () => ({ ...contract, operations: { generate_audio: { language_models: ["lm"] } } })), /different language models/);

  await writeFile(path.join(folder, "one-ace-flash"), "changed");
  await assert.rejects(verifyFlashVulkan(folder, () => contract), /failed verification/);
  await recordHashes(folder, { revision: "0".repeat(40) });
  await assert.rejects(verifyFlashVulkan(folder, () => contract), /different revision/);
  await recordHashes(folder, { revision: pin.revision });
  await writeFile(path.join(folder, "extra.txt"), "");
  await assert.rejects(verifyFlashVulkan(folder, () => contract), /inventory/);
  await rm(path.join(folder, "extra.txt"));
  for (const weights of ["model.safetensors", "licenses/MODEL.GGUF"]) {
    await writeFile(path.join(folder, weights), "");
    await recordHashes(folder, { revision: pin.revision });
    await assert.rejects(verifyFlashVulkan(folder, () => contract), /contains model weights/);
    await rm(path.join(folder, weights));
  }

  await assert.rejects(verifyFlashVulkan(await engineFolder(t, "NOTICE"), () => contract), /license is missing: NOTICE/);
});

test("the engine source is pinned to a full commit", () => {
  assert.match(pin.revision, /^[a-f0-9]{40}$/);
  assert.equal(pin.source, "https://github.com/OpenNativeEngines/ace-music-flash");
});

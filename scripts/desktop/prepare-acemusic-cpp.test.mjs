import assert from "node:assert/strict";
import { cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import models from "../../models/acemusic-cpp-models.json" with { type: "json" };
import pin from "../../models/acemusic-cpp-runtime.json" with { type: "json" };
import { recordHashes, root } from "./common.mjs";
import { acemusicCppNotices, firstComment, languagePatch, packagesAcemusicCpp, patchNotice, verifyAcemusicCpp } from "./prepare-acemusic-cpp.mjs";

const usage = () => "acemusic.cpp 33b15b0 (2026-12-20)\n--lm --dit --decoder --request --out --device --low-vram";

async function engineFolder(t, omitted) {
  const folder = await mkdtemp(path.join(tmpdir(), "labs-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  await mkdir(path.join(folder, "licenses"));
  for (const file of ["am-synth", ...acemusicCppNotices]) {
    if (file !== omitted) await writeFile(path.join(folder, file), file);
  }
  if (omitted !== patchNotice) await cp(languagePatch, path.join(folder, patchNotice));
  await recordHashes(folder, { revision: pin.revision });
  return folder;
}

test("only Windows and Linux packages of the Develop stream contain acemusic.cpp", () => {
  for (const platform of ["windows", "linux"]) {
    assert.equal(packagesAcemusicCpp("develop-23", platform), true);
    for (const tag of [undefined, "", "daily-45", "v0.5.0", "develop-test"]) {
      assert.equal(packagesAcemusicCpp(tag, platform), false, `${platform} ${tag}`);
    }
  }
  assert.equal(packagesAcemusicCpp("develop-23", "macos"), false);
});

test("acemusic.cpp needs its pinned version, its options, all licenses and no weights", async t => {
  const folder = await engineFolder(t);
  await verifyAcemusicCpp(folder, usage);
  await assert.rejects(verifyAcemusicCpp(folder, () => usage().replace("33b15b0", "0000000")), /different version/);
  await assert.rejects(verifyAcemusicCpp(folder, () => usage().replace("--low-vram", "")), /lacks the option --low-vram/);
  await writeFile(path.join(folder, "model.gguf"), "");
  await assert.rejects(verifyAcemusicCpp(folder, usage), /contains model weights/);
  await rm(path.join(folder, "model.gguf"));
  await writeFile(path.join(folder, "am-synth"), "changed");
  await assert.rejects(verifyAcemusicCpp(folder, usage), /failed verification/);
  for (const notice of acemusicCppNotices) {
    await assert.rejects(verifyAcemusicCpp(await engineFolder(t, notice), usage), /license is missing/, notice);
  }
});

test("an engine built with another patch is built again", async t => {
  const folder = await engineFolder(t);
  await writeFile(path.join(folder, patchNotice), "older patch");
  await recordHashes(folder, { revision: pin.revision });
  await assert.rejects(verifyAcemusicCpp(folder, usage), /different patch/);
});

test("source and weights are pinned to full commits, sizes and checksums", () => {
  assert.match(pin.revision, /^[a-f0-9]{40}$/);
  assert.equal(pin.source, "https://github.com/ServeurpersoCom/acemusic.cpp");
  assert.equal(models.source.repository, "Serveurperso/ACE-Music-V1-Flash-GGUF");
  assert.match(models.source.revision, /^[a-f0-9]{40}$/);
  for (const { file, estimated_bytes, sha256 } of models.models) {
    assert(estimated_bytes > 0, file);
    assert.match(sha256, file.endsWith(".gguf") ? /^[a-f0-9]{64}$/ : /^(git:[a-f0-9]{40}|[a-f0-9]{64})$/, file);
    assert.doesNotMatch(file, /mert|sheetsage|encoder|tokenizer/i);
  }
});

test("a license is read from the first comment of a header", () => {
  assert.equal(firstComment("/*====\n  MIT\n====*/\nint main;"), "MIT\n");
  assert.throws(() => firstComment("int main;"), /comment is missing/);
});

test("the notices name the engine, its patch and the origin of the weights", async () => {
  const text = await readFile(path.join(root, "THIRD_PARTY_NOTICES.md"), "utf8");
  for (const part of [pin.revision, models.source.revision, "acemusic-language.patch", "py3langid", "yyjson", "minimp3"]) {
    assert(text.includes(part), part);
  }
});

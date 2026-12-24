import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { flashModels, flashWeights, verifyFlashBoundary } from "./flash-boundary.mjs";
import { sha256 } from "./release-assets.mjs";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = file => readFile(path.join(root, file), "utf8");
const catalog = JSON.parse(await read("models/catalog.json"));
const flash = catalog.models.filter(model => model.provider === "ace-music-flash");

test("a package with Flash weights, its program or mails is rejected", async t => {
  const folder = await mkdtemp(path.join(tmpdir(), "flash-boundary-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const put = async (name, content) => {
    const file = path.join(folder, name);
    await writeFile(file, content);
    return file;
  };
  const renamed = await put("engine.bin", "synthetic weights");
  const fixture = [{ file: "dit/weights.safetensors", estimated_bytes: 17, sha256: await sha256(renamed) }];
  const other = await put("other.bin", "unrelated content");
  await verifyFlashBoundary([other, folder], fixture, sha256);
  await assert.rejects(verifyFlashBoundary([renamed], fixture, sha256), /weights must not/);
  await assert.rejects(verifyFlashBoundary([await put("acemusic.exe", "")], fixture, sha256), /program must not/);
  await assert.rejects(verifyFlashBoundary([await put("approval.eml", "")], fixture, sha256), /Correspondence/);
  await assert.rejects(verifyFlashBoundary([await put("approval.msg", Buffer.from("d0cf11e0a1b11ae1", "hex"))], fixture, sha256), /Correspondence/);
  await verifyFlashBoundary([await put("de.msg", "namespace eval ::tcl::clock {}"), await put("empty.msg", "")], fixture, sha256);
});

test("the repository contains no Flash weights, program or mails", async () => {
  const list = execFileSync("git", ["ls-files", "-z", "--cached", "--others", "--exclude-standard"], { cwd: root, encoding: "utf8" });
  await verifyFlashBoundary(list.split("\0").filter(Boolean).map(file => path.join(root, file)), flashModels, sha256);
});

test("every Flash file comes from one fixed revision of the official repository", () => {
  assert.equal(flashWeights(flash).size > 0, true);
  for (const { source } of flash) {
    assert.equal(source.repository, "ACE-Music/ACE-Music-V1-Flash");
    assert.equal(source.revision, "24af681c6be59f85cca8213a898de2e0b854ea04");
  }
});

test("the converted weights of the Labs feature are compared as well", () => {
  const known = [...flashWeights(flashModels).values()].flat();
  const converted = flashModels.filter(({ file }) => file.endsWith(".gguf"));
  assert.equal(converted.length, 9);
  for (const { file, sha256 } of converted) assert(known.includes(sha256), file);
});

test("README, notices and release texts carry the required attribution", async () => {
  for (const file of ["README.md", "THIRD_PARTY_NOTICES.md", "docs/ace-music-flash.md", "docs/ace-music-flash-release.md"]) {
    assert.match(await read(file), /\[ACE Music\]\(https:\/\/acemusic\.ai\)/, file);
  }
  assert.match(await read("src-tauri/src/bin/music-generator-mcp.rs"), /ACE Music: https:\/\/acemusic\.ai/);
});

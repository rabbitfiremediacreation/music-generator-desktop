import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { discoverCandidates } from "./lora-catalog/discover.mjs";

const revision = "a".repeat(40);
const lfsHash = "b".repeat(64);
const sft = "ACE-Music/acestep-v15-sft";
const sftAlias = "ACE-Step/acestep-v15-sft";
const turbo = "ACE-Music/Ace-Step1.5";
const musicGen = "facebook/musicgen-small";
const sha = (value) => createHash("sha256").update(value).digest("hex");

const catalog = {
  model_families: [
    { id: "sft", provider: "ace-step", base_repository: sft, base_subdirectory: "", base_repository_aliases: [sftAlias] },
    { id: "turbo", provider: "ace-step", base_repository: turbo, base_subdirectory: "acestep-v15-turbo", base_repository_aliases: [] },
    {
      id: "musicgen-small", provider: "audiocraft", base_repository: musicGen, base_subdirectory: "",
      base_repository_aliases: [], app_base_revision: "c".repeat(40),
    },
  ],
  entries: [{
    format: "peft_lora",
    source: { repository: "artist/published", revision: "e".repeat(40), directory: "" },
    compatibility: { family: "sft", declared_base_repository: sftAlias },
  }],
};

function model(variants, metadata = {}) {
  const siblings = [];
  const configurations = new Map();
  for (const [directory, { base = sft, config = {}, size = 1024, metadataSize = size }] of Object.entries(variants)) {
    const prefix = directory ? `${directory}/` : "";
    const rfilename = `${prefix}adapter_config.json`;
    const bytes = Buffer.from(JSON.stringify({ peft_type: "LORA", r: 4, lora_alpha: 8, base_model_name_or_path: base, ...config }));
    siblings.push({ rfilename, size: bytes.length });
    siblings.push({ rfilename: `${prefix}adapter_model.safetensors`, size, lfs: { sha256: lfsHash, size: metadataSize } });
    configurations.set(rfilename, bytes);
  }
  return { sha: revision, siblings, configurations, cardData: { license: "apache-2.0" }, ...metadata };
}

function mockHub(models, results) {
  const fetches = [];
  const configFiles = [];
  const bases = [];
  return {
    fetches,
    configFiles,
    bases,
    async listAdapters(base, limit) {
      bases.push(base);
      assert.equal(limit, 4);
      return results[base] ?? [];
    },
    async modelInfo(repository) {
      fetches.push(repository);
      const id = Object.keys(models).find(name => name.toLowerCase() === repository.toLowerCase());
      if (!id) throw new Error("metadata unavailable");
      return { id, ...models[id] };
    },
    async configuration(repository, pinned, path) {
      assert.equal(pinned, revision);
      assert.match(path, /adapter_config\.json$/);
      configFiles.push(`${repository}/${path}`);
      return models[repository].configurations.get(path);
    },
  };
}

test("discovers new variants and repositories from exact configuration and pinned metadata", async () => {
  const newModel = model({ "": { base: sftAlias } }, { cardData: {} });
  const hub = mockHub({
    "artist/new": newModel,
    "artist/published": model({ "": {}, "alternate": { base: `${turbo}/acestep-v15-turbo` } }),
    "artist/wrong": model({ "": { base: "other/acestep-v15-sft" }, "wrong-turbo": { base: turbo } }),
    "artist/wrong-revision": model({ "": { base: musicGen, config: { revision: "d".repeat(40) } } }),
  }, {
    [sft]: [{ id: "artist/published" }, { id: "artist/new" }, { id: "artist/wrong" }, { id: "artist/../bad" }],
    [sftAlias]: [{ id: "ARTIST/NEW" }],
    [musicGen]: [{ id: "artist/wrong-revision" }],
  });
  const { candidates, warnings } = await discoverCandidates(catalog, hub);

  assert.deepEqual(warnings, []);
  assert.deepEqual(candidates.map(({ repository, directory, family }) => [repository, directory, family]), [
    ["artist/new", "", "sft"], ["artist/published", "alternate", "turbo"],
  ]);
  assert.deepEqual(hub.bases, [sft, turbo, musicGen, sftAlias]);
  assert.equal(hub.fetches.filter((repository) => repository.toLowerCase() === "artist/new").length, 1);
  assert.ok(!hub.configFiles.includes("artist/published/adapter_config.json"));
  const source = candidates[0];
  assert.equal(source.id, sha(`artist/new\n${revision}\n`));
  assert.equal(source.base_revision, null);
  assert.equal(source.license, null);
  const bytes = newModel.configurations.get("adapter_config.json");
  assert.equal(source.download_bytes, bytes.length + 1024);
  assert.deepEqual(source.files, [
    { path: "adapter_config.json", size_bytes: bytes.length, sha256: sha(bytes), role: "peft_config" },
    { path: "adapter_model.safetensors", size_bytes: 1024, sha256: lfsHash, role: "weights" },
  ]);
});

test("skips gated, invalid and unsupported artifacts, while reporting unavailable metadata", async () => {
  const variants = model({
    broken: {},
    dora: { config: { use_dora: true } },
    multibase: { base: [sft, sftAlias] },
    oversized: { size: 5 * 1024 ** 3 },
    inconsistent: { metadataSize: 1001 },
    "../unsafe": {},
  });
  variants.configurations.set("broken/adapter_config.json", Buffer.from("{}"));
  const hub = mockHub({
    "artist/disabled": model({ "": {} }, { disabled: true }),
    "artist/gated": model({ "": {} }, { gated: "auto" }),
    "artist/published": variants,
  }, { [sft]: [{ id: "artist/gated" }, { id: "artist/disabled" }, { id: "artist/unavailable" }] });
  const { candidates, warnings } = await discoverCandidates(catalog, hub);
  assert.deepEqual(candidates, []);
  assert.deepEqual(hub.configFiles, [
    "artist/published/broken/adapter_config.json", "artist/published/dora/adapter_config.json",
    "artist/published/multibase/adapter_config.json",
  ]);
  assert.deepEqual(warnings.map(({ repository, check }) => [repository, check]), [
    ["artist/published", "broken/adapter_config.json"], ["artist/unavailable", "discover-repository"],
  ]);
});

test("bounds the number of new repositories inspected from tag results", async () => {
  const families = Array.from({ length: 10 }, (_, index) => ({
    id: `base-${index}`, provider: "ace-step", base_repository: `owner/base-${index}`,
    base_repository_aliases: [], base_subdirectory: "",
  }));
  const results = Object.fromEntries(families.map(({ id, base_repository }) => [
    base_repository, Array.from({ length: 5 }, (_, index) => ({ id: `artist/${id}-${index}` })),
  ]));
  const hub = mockHub({}, results);
  await discoverCandidates({ model_families: families, entries: [] }, hub);
  assert.equal(hub.fetches.length, 24);
  assert.ok(hub.fetches.every((repository) => !repository.endsWith("-4")));
  assert.ok(families.every(({ id }) => hub.fetches.includes(`artist/${id}-0`)));
});

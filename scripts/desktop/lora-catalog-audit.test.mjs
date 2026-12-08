import assert from "node:assert/strict";
import { it } from "node:test";
import { auditEntries } from "./lora-catalog/audit.mjs";
import { configurationPin, reportedFamily } from "./lora-catalog/evidence.mjs";
import { createHub } from "./lora-catalog/hub.mjs";

const repository = "TTS-AGI/example-lora";
const revision = "a".repeat(40);
const newer = "b".repeat(40);
const weightHash = "c".repeat(64);
const sft = "acestep-v15-sft";
const standard = `ACE-Step/${sft}`;
const config = Buffer.from(JSON.stringify({ base_model_name_or_path: standard, revision: null }));

function file(path, role, sizeBytes, sha256) {
  return { path, role, size_bytes: sizeBytes, sha256 };
}

function family(id, repository, aliases = [], directory = "") {
  return { id, base_repository: repository, base_repository_aliases: aliases, base_subdirectory: directory };
}

function fixture() {
  const { sizeBytes, sha256 } = configurationPin(config);
  return {
    model_families: [
      family(sft, `ACE-Music/${sft}`, [standard]),
      family("acestep-v15-xl-sft", "ACE-Music/acestep-v15-xl-sft"),
      family("acestep-v15-turbo", "ACE-Music/Ace-Step1.5", ["ACE-Step/Ace-Step1.5"], "acestep-v15-turbo"),
    ],
    entries: [{
      entry_id: "test-adapter",
      source: { repository, revision, directory: "variant" },
      access: "public_ungated",
      files: [
        file("variant/adapter_config.json", "peft_config", sizeBytes, sha256),
        file("variant/adapter_model.safetensors", "weights", 40_000, weightHash),
      ],
      license: { declared_identifier: "apache-2.0" },
      compatibility: { provider: "ace-step", family: sft, training_base_revision: null },
      recommendation: { status: "curated" },
    }],
  };
}

function metadata(sha, { license = "apache-2.0", body = config, hash = weightHash } = {}) {
  return {
    sha, cardData: { license, base_model: ["ACE-Step/acestep-v15-sft", "ACE-Music/acestep-v15-xl-sft"] },
    siblings: [
      { rfilename: "variant/adapter_config.json", size: body.length },
      { rfilename: "variant/adapter_model.safetensors", size: 40_000, lfs: { size: 40_000, sha256: hash } },
    ],
  };
}

function mockHub({ head = metadata(newer), pinned = metadata(revision), headConfig = config } = {}) {
  return {
    async modelInfo(repo, pin) {
      assert.equal(repo, repository);
      if (pin) assert.equal(pin, revision);
      const result = pin ? pinned : head;
      if (result instanceof Error) throw result;
      return result;
    },
    async configuration(repo, pin, path) {
      assert.equal(repo, repository);
      assert.equal(path, "variant/adapter_config.json");
      assert.ok([revision, newer].includes(pin));
      return pin === revision ? config : headConfig;
    },
  };
}

it("ignores a new Hub commit when the adapter files and declarations are unchanged", async () => {
  assert.deepEqual(await auditEntries(fixture(), mockHub()), { reviews: [], errors: [], completeEntries: 1 });
});

it("records changed LFS hash, configuration, license and exact base at the observed revision", async () => {
  const body = Buffer.from(JSON.stringify({ base_model_name_or_path: "ACE-Music/acestep-v15-xl-sft", revision: newer }));
  const head = metadata(newer, { license: "mit", body, hash: "d".repeat(64) });
  const catalog = fixture();
  const saved = structuredClone(catalog);
  const result = await auditEntries(catalog, mockHub({ head, headConfig: body }));
  assert.deepEqual(catalog, saved);
  assert.deepEqual(result.errors, []);
  const [review] = result.reviews;
  assert.equal(review.pinnedRevision, revision);
  assert.equal(review.observedRevision, newer);
  assert.equal(review.status, "curated");
  assert.deepEqual(review.changes.map(change => change.kind), [
    "head_file_changed", "head_file_changed", "license_changed", "base_family_changed", "base_revision_changed",
  ]);
  assert.deepEqual(review.changes[0].observed, configurationPin(body));
  assert.deepEqual(review.changes[1].observed, { sizeBytes: 40_000, sha256: "d".repeat(64) });
});

it("flags a confirmed missing pin and preserves nonauthoritative transport and permission failures as diagnostics", async () => {
  const missing = Object.assign(new Error("gone"), { status: 404 });
  const { reviews, errors } = await auditEntries(fixture(), mockHub({ pinned: missing }));
  assert.deepEqual(errors, []);
  assert.deepEqual(reviews[0].changes.map(change => change.kind), ["pinned_source_unavailable"]);
  for (const status of [401, 403, 429, 503]) {
    const error = Object.assign(new Error("Unavailable"), { status });
    const result = await auditEntries(fixture(), mockHub({ pinned: error }));
    assert.deepEqual(result.reviews, []);
    assert.deepEqual(result.errors, [{ repository, revision, message: "Unavailable" }]);
    assert.equal(result.completeEntries, 0);
  }
});

it("reports changes at the installed pin separately and rejects inconsistent LFS metadata", async () => {
  const pinned = metadata(revision, { hash: "d".repeat(64) });
  const head = metadata(newer);
  head.siblings[1].lfs.size = 1;
  const { reviews, errors } = await auditEntries(fixture(), mockHub({ pinned, head }));
  assert.deepEqual(reviews[0].changes.map(change => change.kind), ["pinned_file_mismatch"]);
  assert.equal(errors.length, 1);
  assert.match(errors[0].message, /inconsistent LFS/);
});

it("requires an approved base owner and exact checkpoint path for aliases", () => {
  const catalog = fixture();
  assert.equal(reportedFamily(catalog, standard), sft);
  assert.equal(reportedFamily(catalog, `impostor/${sft}`), null);
  assert.equal(reportedFamily(catalog, "ACE-Step/Ace-Step1.5"), null);
  assert.equal(reportedFamily(catalog, "ACE-Step/Ace-Step1.5/acestep-v15-turbo"), "acestep-v15-turbo");
  assert.equal(reportedFamily(catalog, [standard, "ACE-Music/acestep-v15-xl-sft"]), null);
});

it("caches Hub lookups per run, keeps configuration on exact pins and refuses weight requests", async () => {
  const urls = [];
  const hub = createHub(async url => {
    urls.push(url.toString());
    return new Response(url.pathname.startsWith("/api/") ? JSON.stringify(metadata(revision)) : config);
  });
  await Promise.all([hub.modelInfo(repository, revision), hub.modelInfo(repository, revision)]);
  await hub.configuration(repository, revision, "variant/adapter_config.json");
  await assert.rejects(hub.configuration(repository, "main", "variant/adapter_config.json"), /path or revision/);
  await assert.rejects(hub.configuration(repository, revision, "../adapter_config.json"), /path or revision/);
  await assert.rejects(hub.configuration(repository, revision, "variant/adapter_model.safetensors"), /path or revision/);
  assert.deepEqual(urls, [
    `https://huggingface.co/api/models/${repository}/revision/${revision}?blobs=true`,
    `https://huggingface.co/${repository}/resolve/${revision}/variant/adapter_config.json`,
  ]);
});

it("rejects unexpected redirect destinations and oversized configuration bodies", async () => {
  const redirected = createHub(async () => Response.redirect("https://example.test/private"));
  await assert.rejects(redirected.modelInfo(repository), /Unapproved Hugging Face redirect/);
  const oversized = createHub(async () => new Response(Buffer.alloc(65_537)));
  await assert.rejects(oversized.configuration(repository, revision, "adapter_config.json"), /exceeds size limit/);
});

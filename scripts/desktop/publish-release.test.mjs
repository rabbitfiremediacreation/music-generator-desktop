import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtemp, mkdir, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { appcastName, applicationVersions, engineAssetName, engineManifestName, expectedAssets, releaseTargets, sha256, streamTargets, validateAssets, validateReleaseVersion } from "./release-assets.mjs";
import { publishRelease } from "./publish-release.mjs";
import { intelFeedAssets } from "./intel-feed.mjs";

const tag = "v0.1.0";
const targets = ["macos-arm64", "windows-x64", "linux-x64", "linux-x64-cuda"];

async function fixture(t, target = "windows-x64") {
  const directory = await mkdtemp(path.join(tmpdir(), "music-release-test-"));
  t.after(() => rm(directory, { recursive: true, force: true }));
  for (const name of expectedAssets(tag, target).filter(name => !name.endsWith(".sha256"))) {
    const file = path.join(directory, name);
    await writeFile(file, `Test bundle for ${target}: ${name}`);
    await writeFile(`${file}.sha256`, `${await sha256(file)}  ${name}\n`);
  }
  const engine = engineAssetName(tag.slice(1), target, "ace-step");
  const manifest = engineManifestName(target);
  const contents = "Engine archive fixture";
  const archive = path.join(directory, engine);
  await writeFile(archive, contents);
  const digest = await sha256(archive);
  await writeFile(`${archive}.sha256`, `${digest}  ${engine}\n`);
  const record = path.join(directory, manifest);
  await writeFile(record, JSON.stringify({ format: 1, tag, packages: [{ id: "ace-step", file: engine, sha256: digest, bytes: contents.length, unpacked_bytes: 25 }] }));
  await writeFile(`${record}.sha256`, `${await sha256(record)}  ${manifest}\n`);
  const published = [engine, `${engine}.sha256`, manifest, `${manifest}.sha256`, ...expectedAssets(tag, target)];
  return { repository: "owner/desktop", tag, target, directory, published };
}

function fakeClient(assets = [], prerelease = true) {
  const uploaded = [];
  const downloaded = [];
  return {
    uploaded, downloaded,
    release: async () => ({ tag_name: tag, draft: false, prerelease, assets }),
    digest: async asset => { downloaded.push(asset.name); return asset.downloadDigest; },
    upload: async asset => { uploaded.push(asset.name); assets.push({ ...asset }); },
  };
}

for (const target of targets) {
  test(`publishes exactly the expected ${target} files, including checksums`, async t => {
    const options = await fixture(t, target);
    const client = fakeClient();
    await publishRelease(options, client);
    assert.deepEqual(client.uploaded, options.published);
  });
}

test("attaches the macOS package to a preview build, whose tag does not contain the version", async t => {
  const options = await fixture(t, "macos-arm64");
  const preview = "develop-12";
  const record = path.join(options.directory, engineManifestName("macos-arm64"));
  await writeFile(record, JSON.stringify({ ...JSON.parse(await readFile(record, "utf8")), tag: preview }));
  await writeFile(`${record}.sha256`, `${await sha256(record)}  ${path.basename(record)}\n`);
  const client = { ...fakeClient(), release: async () => ({ tag_name: preview, draft: false, prerelease: true, assets: [] }) };
  const assets = await publishRelease({ ...options, tag: preview, versionTag: tag }, client);
  assert.deepEqual(client.uploaded, options.published);
  assert.deepEqual(assets.map(asset => asset.name), options.published);
});

test("requires a checksummed stable macOS appcast and uploads it after the archive", async t => {
  const options = { ...await fixture(t, "macos-arm64"), requireAppcast: true };
  const client = fakeClient([], false);
  await assert.rejects(publishRelease(options, client), /missing or unexpected/);
  assert.deepEqual(client.uploaded, []);
  const name = appcastName(options.target);
  const file = path.join(options.directory, name);
  await writeFile(file, "Signed appcast fixture");
  await writeFile(`${file}.sha256`, `${await sha256(file)}  ${name}\n`);
  await publishRelease(options, client);
  const intel = appcastName("macos-x64");
  assert.deepEqual(client.uploaded, [...options.published, name, `${name}.sha256`, intel, `${intel}.sha256`]);
});

test("stable releases keep offering Intel Macs the signed 0.4.1 package and nothing newer", async () => {
  const [feed, checksum] = await intelFeedAssets();
  assert.deepEqual([feed.name, checksum.name], ["appcast-macos-x64.xml", "appcast-macos-x64.xml.sha256"]);
  const xml = await readFile(feed.file, "utf8");
  const enclosures = [...xml.matchAll(/<enclosure url="([^"]+)"/g)].map(match => match[1]);
  assert.deepEqual(enclosures, ["https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/v0.4.1/Music-Generator-0.4.1-macos-x64.zip"]);
  assert.match(xml, /<sparkle:version>0\.4\.1<\/sparkle:version>/);
  assert.match(xml, /<!-- sparkle-signatures:\nedSignature: [A-Za-z0-9+/]{86}==\nlength: \d+\n-->\n$/);
});

test("Intel Macs get no feed from previews or other platforms", async t => {
  for (const [target, prerelease] of [["macos-arm64", true], ["windows-x64", false]]) {
    const options = await fixture(t, target);
    const client = fakeClient([], prerelease);
    await publishRelease(options, client);
    assert(!client.uploaded.some(name => name.includes("macos-x64")), target);
  }
});

test("a manual stable retry still attaches the Intel feed", async t => {
  const options = await fixture(t, "macos-arm64");
  const client = fakeClient([], false);
  await publishRelease(options, client);
  const intel = appcastName("macos-x64");
  assert.deepEqual(client.uploaded, [...options.published, intel, `${intel}.sha256`]);
});

test("platform asset sets contain six distinct bundles and six checksums", () => {
  const names = targets.flatMap(target => expectedAssets(tag, target));
  assert.equal(names.length, 12);
  assert.equal(new Set(names).size, 12);
  assert.equal(names.filter(name => name.endsWith(".sha256")).length, 6);
  assert.throws(() => expectedAssets(tag, "macos-x64"), /Unknown release platform/);
  assert.throws(() => expectedAssets(tag, "linux-arm64"), /Unknown release platform/);
  assert.throws(() => expectedAssets("main", "windows-x64"), /Invalid release tag/);
});

test("preview streams publish every release platform except Linux CUDA", () => {
  assert.deepEqual(streamTargets, ["macos-arm64", "windows-x64", "linux-x64"]);
  assert.deepEqual(releaseTargets, [...streamTargets, "linux-x64-cuda"]);
});

test("requires both the portable ZIP and MSI before publishing Windows", async t => {
  const options = await fixture(t);
  const installer = `Music-Generator-${tag.slice(1)}-windows-x64.msi`;
  await rm(path.join(options.directory, installer));
  await assert.rejects(publishRelease(options, {
    release: () => assert.fail("Incomplete Windows assets must not reach GitHub"),
  }), /missing or unexpected/);
});

test("requires matching npm, Cargo and Tauri versions and an exact v-prefixed tag", async () => {
  const versions = await applicationVersions(fileURLToPath(new URL("../../", import.meta.url)));
  validateReleaseVersion(`v${versions[0]}`, versions);
  for (const invalid of [["0.1.0", "0.2.0", "0.1.0"], ["0.1.0", undefined, "0.1.0"], []]) {
    assert.throws(() => validateReleaseVersion(tag, invalid));
  }
  assert.throws(() => validateReleaseVersion("v0.2.0", ["0.1.0", "0.1.0", "0.1.0"]), /versions differ/);
  assert.throws(() => validateReleaseVersion("0.1.0", ["0.1.0", "0.1.0", "0.1.0"]), /versions differ/);
});

test("rejects missing, unexpected and corrupt files before contacting GitHub", async t => {
  const mutations = [
    async (directory, name) => rm(path.join(directory, `${name}.sha256`)),
    async directory => writeFile(path.join(directory, "unexpected.zip"), "unexpected"),
    async (directory, name) => writeFile(path.join(directory, name), "corrupt"),
    async (directory, name) => writeFile(path.join(directory, `${name}.sha256`), `${"0".repeat(64)}  ../other.zip\n`),
  ];
  for (const mutate of mutations) {
    const options = await fixture(t);
    const [name] = expectedAssets(tag, options.target);
    await mutate(options.directory, name);
    await assert.rejects(publishRelease(options, { release: () => assert.fail("GitHub must not be called") }));
  }
});

test("rejects directories and symlinks masquerading as release assets", async t => {
  for (const kind of ["directory", "symlink"]) {
    const options = await fixture(t);
    const [name] = expectedAssets(tag, options.target);
    const file = path.join(options.directory, name);
    await rm(file);
    if (kind === "directory") await mkdir(file);
    else await symlink(`${file}.sha256`, file);
    await assert.rejects(validateAssets(tag, options.target, options.directory), /regular file/);
  }
});

test("rejects an engine ZIP that differs from the manifest even with a matching checksum file", async t => {
  const options = await fixture(t);
  const [name] = options.published;
  const archive = path.join(options.directory, name);
  await writeFile(archive, "different engine");
  await writeFile(`${archive}.sha256`, `${await sha256(archive)}  ${name}\n`);
  await assert.rejects(validateAssets(tag, options.target, options.directory), /Engine archive does not match manifest/);
});

test("skips identical assets and preserves unrelated platforms", async t => {
  const options = await fixture(t);
  const assets = await validateAssets(tag, options.target, options.directory);
  const existing = [...assets, { name: "other-platform.zip", digest: "sha256:unrelated" }];
  const client = fakeClient(existing);
  await publishRelease(options, client);
  assert.deepEqual(client.uploaded, []);
  assert.deepEqual(client.downloaded, []);
  assert.equal(existing.length, assets.length + 1);
});

test("hashes existing assets when GitHub has no digest", async t => {
  const options = await fixture(t);
  const assets = await validateAssets(tag, options.target, options.directory);
  const client = fakeClient(assets.map(({ name, digest }) => ({ name, downloadDigest: digest })));
  await publishRelease(options, client);
  assert.deepEqual(client.uploaded, []);
  assert.deepEqual(client.downloaded, assets.map(asset => asset.name));
});

test("a conflicting existing checksum blocks every upload, including missing bundles", async t => {
  const options = await fixture(t);
  const [, checksum] = expectedAssets(tag, options.target);
  const client = fakeClient([{ name: checksum, digest: `sha256:${"0".repeat(64)}` }]);
  await assert.rejects(publishRelease(options, client), /Existing release asset differs/);
  assert.deepEqual(client.uploaded, []);
});

test("retries a partial upload without overwriting its successful files", async t => {
  const options = await fixture(t, "macos-arm64");
  const client = fakeClient();
  const upload = client.upload;
  client.upload = async asset => {
    if (client.uploaded.length === 1) throw Error("Upload interrupted");
    await upload(asset);
  };
  await assert.rejects(publishRelease(options, client), /Upload interrupted/);
  assert.equal(client.uploaded.length, 1);
  client.upload = upload;
  await publishRelease(options, client);
  assert.deepEqual(client.uploaded, options.published);
});

test("rejects drafts and an unexpected release tag before uploading", async t => {
  const options = await fixture(t);
  for (const release of [{ tag_name: tag, draft: true }, { tag_name: "v9.0.0", draft: false }]) {
    const client = fakeClient();
    client.release = async () => release;
    await assert.rejects(publishRelease(options, client));
    assert.deepEqual(client.uploaded, []);
  }
});

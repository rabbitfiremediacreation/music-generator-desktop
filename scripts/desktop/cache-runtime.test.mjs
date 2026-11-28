import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { findRuntimeArtifact, runtimeCacheKey, runtimeCachePrefix, verifyArchive } from "./cache-runtime.mjs";
import { hash } from "./common.mjs";
import { desktopTarget } from "./targets.mjs";

test("native runtime cache keeps both Linux backends and Mac architectures separate", async () => {
  const targets = [desktopTarget("linux", "x64", "vulkan"), desktopTarget("linux", "x64", "cuda"), desktopTarget("macos", "arm64"), desktopTarget("macos", "x64")];
  const keys = await Promise.all(targets.map(runtimeCacheKey));
  const prefixes = await Promise.all(targets.map(runtimeCachePrefix));
  assert.equal(new Set(prefixes).size, 4);
  for (const [index, key] of keys.entries()) assert(key.startsWith(prefixes[index]));
  assert.equal(new Set(keys).size, 4);
  assert.equal(await runtimeCacheKey(targets[1]), keys[1]);
});

test("Apple Silicon preview builds use a different runtime cache when Magenta is enabled", async () => {
  const build = desktopTarget("macos", "arm64");
  const previous = process.env.MUSIC_GENERATOR_MAGENTA;
  try {
    process.env.MUSIC_GENERATOR_MAGENTA = "0";
    const standard = await runtimeCacheKey(build);
    process.env.MUSIC_GENERATOR_MAGENTA = "1";
    assert.notEqual(await runtimeCacheKey(build), standard);
  } finally {
    if (previous === undefined) delete process.env.MUSIC_GENERATOR_MAGENTA;
    else process.env.MUSIC_GENERATOR_MAGENTA = previous;
  }
});

const repository = "owner/desktop", key = "native-cuda-key", mainTip = "a".repeat(40);
const commit = id => id.toString(16).padStart(40, "0");
const artifactOf = id => ({ id, name: key, digest: `sha256:${id}`, workflow_run: { id } });
const trustedRun = id => ({ conclusion: "success", path: ".github/workflows/desktop.yml", event: "push", head_sha: commit(id), head_repository: { full_name: repository } });

// Fakes the GitHub routes used to list artifacts, read runs and compare commits with main.
function github({ pages, runs = {}, unreviewed = [] }) {
  const routes = [];
  const api = async route => {
    routes.push(route);
    if (route.includes("/artifacts?")) return { artifacts: pages[Number(new URL(route, "https://api.test").searchParams.get("page")) - 1] ?? [] };
    if (route.endsWith("/git/ref/heads/main")) return { object: { sha: mainTip } };
    const last = route.split("/").at(-1);
    if (route.includes("/compare/")) {
      const [base, head] = last.split("?")[0].split("...");
      assert.equal(base, mainTip);
      return { status: unreviewed.map(commit).includes(head) ? "diverged" : "behind" };
    }
    return { ...trustedRun(Number(last)), ...runs[last] };
  };
  return { api, routes };
}

test("cross-release cache rejects expired, failed, foreign, unrelated workflow and unchecksummed artifacts", async () => {
  const artifacts = [
    { ...artifactOf(1), expired: true },
    { ...artifactOf(2), name: "other-backend" },
    ...[3, 4, 5].map(artifactOf),
    { ...artifactOf(6), digest: null },
    artifactOf(7),
  ];
  const { api, routes } = github({ pages: [artifacts], runs: {
    3: { conclusion: "failure" }, 4: { path: ".github/workflows/other.yml" }, 5: { head_repository: { full_name: "other/repo" } },
  } });
  assert.equal((await findRuntimeArtifact(repository, key, api)).id, 7);
  for (const id of [1, 2, 6]) assert(!routes.some(route => route.endsWith(`/actions/runs/${id}`)));
  assert.equal(await findRuntimeArtifact(repository, key, github({ pages: [[]] }).api), undefined);
});

test("cross-release cache only reuses runtimes that push, schedule or release runs built from main", async () => {
  const find = (run, unreviewed = []) => findRuntimeArtifact(repository, key, github({ pages: [[artifactOf(1)]], runs: { 1: run }, unreviewed }).api);
  for (const event of ["push", "schedule", "release"]) {
    assert.equal((await find({ event })).id, 1);
    assert.equal(await find({ event }, [1]), undefined, `${event} run outside main`);
  }
  for (const event of ["pull_request", "pull_request_target", "workflow_dispatch", undefined]) {
    assert.equal(await find({ event }), undefined, `${event} run`);
  }
  assert.equal(await find({ head_sha: "main" }), undefined);
});

test("cross-release cache finds a trusted runtime behind a full page of untrusted ones", async () => {
  const untrusted = Array.from({ length: 100 }, (_, index) => artifactOf(index + 1));
  const runs = Object.fromEntries(untrusted.map(({ id }) => [id, { event: "pull_request" }]));
  const { api, routes } = github({ pages: [untrusted, [artifactOf(101)]], runs });
  assert.equal((await findRuntimeArtifact(repository, key, api)).id, 101);
  assert.equal(routes.filter(route => route.endsWith("/git/ref/heads/main")).length, 1);
});

test("downloaded runtime archives must match the checksum recorded for the artifact", async () => {
  const work = await mkdtemp(path.join(tmpdir(), "runtime-archive-test-"));
  try {
    const archive = path.join(work, "cache.zip");
    await writeFile(archive, "runtime");
    await verifyArchive(archive, `sha256:${await hash(archive)}`);
    await assert.rejects(verifyArchive(archive, `sha256:${"0".repeat(64)}`), /checksum mismatch/);
    for (const missing of [undefined, null, ""]) await assert.rejects(verifyArchive(archive, missing), /no checksum/);
  } finally { await rm(work, { recursive: true, force: true }); }
});

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { offerMacBuild } from "./preview-feed-fixture.mjs";

const script = fileURLToPath(new URL("./bundle-changes.sh", import.meta.url));
const everything = { bundles: "true", rust: "true" };
const rustOnly = { bundles: "false", rust: "true" };
const nothing = { bundles: "false", rust: "false" };
const skip = process.platform === "win32";

/** Creates an empty repository in which every commit changes one file. */
async function repository(t) {
  const directory = await mkdtemp(path.join(tmpdir(), "bundle-changes-test-"));
  t.after(() => rm(directory, { recursive: true, force: true }));
  const git = (...args) => execFileSync("git", ["-c", "user.name=Test", "-c", "user.email=test@example.com", ...args],
    { cwd: directory, encoding: "utf8" }).trim();
  let revision = 0;
  git("init", "--quiet");
  return {
    git,
    directory,
    async commit(file) {
      const target = path.join(directory, file);
      await mkdir(path.dirname(target), { recursive: true });
      await writeFile(target, String(++revision));
      git("add", ".");
      git("commit", "--quiet", "-m", file);
      return git("rev-parse", "HEAD");
    },
    decide(env) {
      const output = execFileSync("bash", [script],
        { cwd: directory, encoding: "utf8", env: { ...process.env, ...env }, stdio: ["ignore", "pipe", "ignore"] });
      return Object.fromEntries(output.trim().split("\n").map(line => line.split("=")));
    },
  };
}

test("only pull requests to main build every platform", { skip }, async t => {
  const { commit, decide } = await repository(t);
  const base = await commit("src/app.ts");
  const code = await commit("src/app.ts");
  const docs = await commit("docs/guide.md");
  const pull = (PR_BASE_REF, PR_BASE, PR_HEAD) => decide({ GITHUB_EVENT_NAME: "pull_request", PR_BASE_REF, PR_BASE, PR_HEAD });

  assert.deepEqual(pull("main", base, code), everything);
  for (const branch of ["develop", "release/0.6.0", "t3/feature"]) {
    assert.deepEqual(pull(branch, base, code), rustOnly, branch);
  }
  for (const branch of ["main", "develop"]) assert.deepEqual(pull(branch, code, docs), nothing, branch);
});

test("a docs push still builds code that no Dev build contains yet", { skip }, async t => {
  const { git, directory, commit, decide } = await repository(t);
  const push = GITHUB_SHA => decide({ GITHUB_EVENT_NAME: "push", GITHUB_SHA });

  assert.deepEqual(push(await commit("src/app.ts")), everything, "without an earlier Dev build");
  git("tag", "develop-9");
  offerMacBuild(directory, "develop", 9);
  assert.deepEqual(push(await commit("docs/guide.md")), nothing);
  await commit("src/app.ts");
  git("tag", "daily-10");
  git("tag", "v0.6.0");
  assert.deepEqual(push(await commit("docs/guide.md")), everything, "after a superseded code push");
});

test("a docs push makes up for a macOS package that the last Dev build lacks", { skip }, async t => {
  const { git, directory, commit, decide } = await repository(t);
  await commit("src/app.ts");
  git("tag", "develop-9");
  offerMacBuild(directory, "develop", 9);
  await commit("src/app.ts");
  git("tag", "develop-10");
  const docs = { GITHUB_EVENT_NAME: "push", GITHUB_SHA: await commit("docs/guide.md") };

  assert.deepEqual(decide(docs), everything, "without the macOS package of build 10");
  offerMacBuild(directory, "develop", 10);
  assert.deepEqual(decide(docs), nothing, "with it");
  git("tag", "--delete", "develop-10");
  assert.deepEqual(decide(docs), everything, "when the tag of the offered build is gone");
});

test("releases, nightly and manual runs build every platform", { skip }, async t => {
  const { decide } = await repository(t);
  for (const GITHUB_EVENT_NAME of ["release", "schedule", "workflow_dispatch"]) {
    assert.deepEqual(decide({ GITHUB_EVENT_NAME }), everything, GITHUB_EVENT_NAME);
  }
});

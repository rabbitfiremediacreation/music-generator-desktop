import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { runInNewContext } from "node:vm";
import { load } from "js-yaml";
import { releaseTargets } from "./release-assets.mjs";

const directory = new URL("../../.github/workflows/", import.meta.url);

async function readWorkflow(filename) {
  return load(await readFile(new URL(filename, directory), "utf8"));
}

test("all external workflow actions and reusable workflows use full commit SHAs", async () => {
  for (const filename of await readdir(directory)) {
    if (!/\.ya?ml$/.test(filename)) continue;
    const workflow = await readWorkflow(filename);
    for (const [name, job] of Object.entries(workflow.jobs)) {
      for (const { uses } of [job, ...(job.steps ?? [])]) {
        if (!uses || uses.startsWith("./")) continue;
        assert.match(uses, /@[a-f0-9]{40}$/, `${filename} / ${name}: ${uses}`);
      }
    }
  }
});

test("only publishing jobs on release or develop events can write repository contents", async () => {
  const desktop = await readWorkflow("desktop.yml");
  assert.equal(desktop.permissions.contents, "read");
  const contentWriters = Object.fromEntries(Object.entries(desktop.jobs)
    .filter(([, job]) => job.permissions?.contents === "write")
    .map(([name, job]) => [name, job.if]));
  assert.deepEqual(contentWriters, {
    "publish-release": "github.event_name == 'release' && github.event.action == 'published'",
    "publish-stable-notes": "github.event_name == 'release' && !github.event.release.prerelease",
    "publish-stream": "always() && needs.rust.result == 'success' && needs.build.result == 'success' && "
      + "github.ref == 'refs/heads/develop' && (github.event_name == 'push' || github.event_name == 'schedule')",
    "publish-stream-macos": "always() && needs.publish-stream.result == 'success' && needs.sign-macos.result == 'success'",
  });

  const docs = await readWorkflow("docs.yml");
  assert.equal(docs.permissions.contents, "read");
  for (const job of Object.values(docs.jobs)) {
    assert.notEqual(job.permissions?.contents, "write");
  }
  assert.equal(docs.jobs.deploy.if, "github.ref == 'refs/heads/main' && github.event_name == 'workflow_dispatch'");
});

test("the LoRA audit is read-only and only a trusted develop run with findings can publish a draft review", async () => {
  const workflow = await readWorkflow("lora-catalog.yml");
  assert.deepEqual(workflow.permissions, { contents: "read" });
  assert.deepEqual(Object.keys(workflow.on), ["schedule", "workflow_dispatch"]);
  assert.equal(workflow.on.workflow_dispatch.inputs.publish.default, false);
  assert.equal(workflow.jobs.audit.permissions, undefined);
  assert.equal(workflow.jobs.audit.steps[0].with["persist-credentials"], false);
  assert.doesNotMatch(JSON.stringify(workflow.jobs.audit), /GH_TOKEN|github\.token|secrets\./);

  const { review } = workflow.jobs;
  assert.equal(review.needs, "audit");
  assert.equal(review.if, [
    "needs.audit.outputs.review-needed == 'true' && github.ref == 'refs/heads/develop' &&",
    "(github.event_name == 'schedule' || (github.event_name == 'workflow_dispatch' && inputs.publish))",
  ].join(" "));
  assert.deepEqual(review.permissions, { contents: "write", "pull-requests": "write" });
  assert.equal(review.steps[0].with["persist-credentials"], false);
  assert.deepEqual(review.steps.filter(step => step.env?.GH_TOKEN).map(step => step.run), [
    'bash scripts/desktop/lora-catalog/publish-review.sh "$RUNNER_TEMP/lora-catalog/review.md"',
  ]);
});

test("only macOS signing receives credentials and publishing waits for the signed packages", async () => {
  const { env, jobs } = await readWorkflow("desktop.yml");
  const signingSecret = /secrets\.(?:APPLE_\w+|SPARKLE_PRIVATE_KEY)\b/;
  assert.doesNotMatch(JSON.stringify(env), signingSecret);
  assert.deepEqual(Object.keys(jobs).filter(name => signingSecret.test(JSON.stringify(jobs[name]))), [
    "sign-macos",
  ]);

  const signing = jobs["sign-macos"];
  assert.deepEqual(signing.permissions, { contents: "read" });
  assert.deepEqual(signing.needs, ["update-notes", "checks"]);
  assert.equal(signing.if, [
    "${{ !cancelled() && needs.checks.result == 'success'",
    "&& (needs.update-notes.result == 'success' || needs.update-notes.result == 'skipped')",
    "&& needs.checks.outputs.bundles == 'true'",
    "&& (github.event_name == 'release' || (github.ref == 'refs/heads/develop' && (github.event_name == 'push' || github.event_name == 'schedule'))) }}",
  ].join(" "));
  assert.deepEqual(signing.strategy.matrix.include.map(target => target.name), ["macos-arm64"]);
  const credentialSteps = signing.steps.filter(step => signingSecret.test(JSON.stringify(step)));
  assert.deepEqual(credentialSteps.map(step => step.run), ["npm run bundle"]);
  assert.ok(signing.steps.some(step => step.run === "node scripts/desktop/verify-bundle.mjs --dmg"));
  assert.ok(!signing.steps.some(step => step.run === "node scripts/desktop/cache-runtime.mjs restore"));
  const signingDownloads = signing.steps.filter(step => step.uses?.startsWith("actions/download-artifact@"));
  assert.deepEqual(signingDownloads.map(step => step.with.name), ["Desktop-update-notes"]);
  for (const step of signing.steps.filter(step => step.uses?.startsWith("actions/cache/"))) {
    assert.match(step.with.key, /^signing-/);
  }
  assert.deepEqual(jobs["publish-release"].needs, ["rust", "build", "sign-macos"]);
  assert.deepEqual(jobs["publish-stream"].needs, ["rust", "build"]);
  assert.deepEqual(jobs["publish-stream-macos"].needs, ["publish-stream", "sign-macos"]);
});

test("release publishing takes verified packages for every supported target from the current workflow run", async () => {
  const { jobs } = await readWorkflow("desktop.yml");
  const publication = jobs["publish-release"];
  assert.deepEqual(publication.strategy.matrix.target, releaseTargets);
  const download = publication.steps.find(step => step.uses?.startsWith("actions/download-artifact@"));
  assert.deepEqual(download.with, { name: "Music-Generator-${{ matrix.target }}", path: "release" });
  for (const job of [jobs.build, jobs["sign-macos"]]) {
    const upload = job.steps.find(step => step.with?.name === "Music-Generator-${{ matrix.name }}");
    assert.deepEqual(upload.with, {
      name: "Music-Generator-${{ matrix.name }}",
      path: "release/*",
      "if-no-files-found": "error",
    });
    assert.ok(job.steps.slice(0, job.steps.indexOf(upload))
      .some(step => step.run === "node scripts/desktop/verify-bundle.mjs"));
  }
});

test("the ordinary build shares runtimes only for releases and develop preview builds", async () => {
  const { jobs } = await readWorkflow("desktop.yml");
  const steps = jobs.build.steps;
  const archive = steps.find(step => step.run === "node scripts/desktop/cache-runtime.mjs pack");
  const upload = steps.find(step => step.with?.path === "${{ steps.shared-archive.outputs.archive }}");
  const trustedUpload = "steps.shared-runtime.outputs.available != 'true' && "
    + "(github.event_name == 'release' || env.UPDATE_STREAM != '')";
  assert.equal(archive.if, trustedUpload);
  assert.equal(upload.if, trustedUpload);
});

/** Returns the targets of a job whose matrix depends on the event and the inputs of a manual run. */
function matrixTargets(job, event_name, bundles, inputs = {}) {
  const expression = job.strategy.matrix.include.replace(/^\$\{\{|\}\}$/g, "").replaceAll("\n", " ");
  const context = { inputs, github: { event_name }, needs: { checks: { outputs: { bundles } } }, fromJSON: JSON.parse };
  return Array.from(runInNewContext(expression, context), target => target.name);
}

test("tests and packages cover the platforms each event needs", async () => {
  const { on, jobs: { rust, build } } = await readWorkflow("desktop.yml");
  const [linux, windows, macos] = ["linux-x64", "windows-x64", "macos-arm64"];
  assert.deepEqual(matrixTargets(rust, "pull_request", "false"), [linux]);
  assert.equal(on.workflow_dispatch.inputs.macos.default, false);
  for (const [event, tests, packages, inputs] of [
    ["pull_request", [linux, windows, macos], [macos, windows, linux]],
    ["workflow_dispatch", [linux, windows], [windows, linux], { macos: false }],
    ["workflow_dispatch", [linux, windows, macos], [macos, windows, linux], { macos: true }],
    // sign-macos builds the macOS packages of these events.
    ["push", [linux, windows], [windows, linux]],
    ["schedule", [linux, windows, macos], [windows, linux]],
    ["release", [linux, windows, macos], [windows, linux, "linux-x64-cuda"]],
  ]) {
    assert.deepEqual(matrixTargets(rust, event, "true", inputs), tests, event);
    assert.deepEqual(matrixTargets(build, event, "true", inputs), packages, event);
  }
});

test("no workflow stores npm caches, which fill the quota once per pull request and save no time", async () => {
  for (const filename of await readdir(directory)) {
    if (!/\.ya?ml$/.test(filename)) continue;
    const { jobs } = await readWorkflow(filename);
    for (const step of Object.values(jobs).flatMap(job => job.steps ?? [])) {
      if (step.uses?.startsWith("actions/setup-node@")) assert.equal(step.with.cache, undefined, filename);
    }
  }
});

test("the merge gate waits for exactly the builds the changes need", async () => {
  const { jobs } = await readWorkflow("desktop.yml");
  const gate = jobs["merge-gate"];
  assert.deepEqual(gate.needs, ["checks", "rust", "build", "sign-macos"]);
  assert.deepEqual(gate.permissions, {});
  const status = gate.steps.find(step => step.env?.SIGNING);
  assert.equal(status.env.SIGNING, "${{ needs.sign-macos.result }}");
  assert.equal(status.env.EXPECTED_SIGNING,
    "${{ needs.checks.outputs.bundles == 'true' && (github.event_name == 'release' || env.UPDATE_STREAM != '') && 'success' || 'skipped' }}");
  assert.equal(status.env.EXPECTED_RUST, "${{ needs.checks.outputs.rust == 'true' && 'success' || 'skipped' }}");
  for (const result of ["RUST", "BUILD", "SIGNING"]) {
    assert.ok(status.run.includes(`"$${result}" == "$EXPECTED_${result}"`), result);
  }
});

test("a push to develop cancels the running build but neither nightly nor release builds", async () => {
  const { on, concurrency } = await readWorkflow("desktop.yml");
  assert.deepEqual(on.push.branches, ["develop"]);
  assert.match(concurrency.group, /github\.event_name == 'push' && 'push'/);
  assert.equal(concurrency["cancel-in-progress"],
    "${{ github.event_name == 'pull_request' || github.event_name == 'workflow_dispatch' || github.event_name == 'push' }}");
});

test("a cancelled run finishes the publication it has started", async () => {
  const { jobs } = await readWorkflow("desktop.yml");
  for (const name of ["publish-stream", "publish-stream-macos"]) {
    for (const step of jobs[name].steps) assert.equal(step.if, "${{ !failure() }}", step.name ?? step.uses);
  }
});

test("the cleanup keeps the two newest releases and the one the Sparkle feed offers", { skip: process.platform === "win32" }, async t => {
  const { jobs } = await readWorkflow("desktop.yml");
  assert.deepEqual(jobs["publish-stream"].concurrency, jobs["publish-stream-macos"].concurrency);
  const { run } = jobs["publish-stream"].steps.find(step => step.name?.startsWith("Retain"));
  const folder = await mkdtemp(path.join(tmpdir(), "stream-cleanup-test-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  await writeFile(path.join(folder, "gh"), `#!/bin/sh
if [ "$1" = api ]; then printf '%s\\n' $TAGS; else echo "$3"; fi
`, { mode: 0o755 });
  const deleted = (tags, active) => execFileSync("bash", ["-eo", "pipefail", "-c", run], {
    encoding: "utf8",
    env: { PATH: `${folder}:${process.env.PATH}`, TAGS: tags.join(" "), ACTIVE_STREAM_TAG: active, UPDATE_STREAM: "develop" },
  }).trim().split("\n").filter(Boolean);

  const tags = ["develop-9", "develop-12", "develop-10", "develop-11"];
  assert.deepEqual(deleted(tags, "develop-12"), ["develop-10", "develop-9"]);
  assert.deepEqual(deleted(tags, "develop-9"), ["develop-10"], "a feed that waits for its next macOS package");
  assert.deepEqual(deleted(tags, ""), ["develop-10", "develop-9"], "a stream without a feed");
  assert.deepEqual(deleted(["develop-9"], "develop-9"), []);
});

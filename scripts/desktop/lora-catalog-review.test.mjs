import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { chmod, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { renderReview, renderSummary } from "./lora-catalog/report.mjs";

test("review shows pinned changes and leaves upstream text inside Markdown code spans", () => {
  const current = "f".repeat(64);
  const proposed = "a".repeat(64);
  const report = renderReview([{
    entryId: "vocals-sft",
    repository: "author/vocals",
    pinnedRevision: "e".repeat(40),
    observedRevision: "d".repeat(40),
    status: "curated",
    changes: [{
      kind: "head_file_changed", path: "adapter_model.safetensors",
      expected: { sizeBytes: 1000, sha256: current },
      observed: { sizeBytes: 2000, sha256: proposed },
    }],
  }], [{
    repository: "author/another",
    revision: "c".repeat(40),
    directory: "",
    family: "acestep-v15-sft",
    license: "unspecified`\n@all",
    files: [{ path: "adapter_model.safetensors", size_bytes: 2000, sha256: proposed }],
  }]);

  assert.match(report, /File changed in current revision/);
  assert.ok(report.includes(`\`1000\` bytes, SHA-256 \`${current}\` → Hub \`2000\` bytes, SHA-256 \`${proposed}\``));
  assert.match(report, /## New adapters for review/);
  assert.ok(report.includes("`unspecified\\u0060\\u000a@all`"));
  assert.doesNotMatch(report, /^@all/m);
});

test("the run summary reports incomplete sources separately from the review", () => {
  assert.match(renderReview([], []), /no confirmed findings/);
  const summary = renderSummary([], [], [{ repository: "author/vocals", message: "HTTP 503" }], []);
  assert.match(summary, /draft PR was left untouched/);
  assert.ok(summary.includes("`author/vocals` · `HTTP 503`"));
});

const publisher = fileURLToPath(new URL("./lora-catalog/publish-review.sh", import.meta.url));
const branch = "automation/lora-catalog-review";
const reviewPath = "docs/lora-catalog-review.md";

test("publisher opens one draft, refreshes it without rewriting history and leaves a ready PR alone",
  { skip: process.platform === "win32" }, async t => {
    const workspace = await mkdtemp(join(tmpdir(), "lora-review-test-"));
    t.after(() => rm(workspace, { recursive: true, force: true }));
    const origin = join(workspace, "origin.git");
    const main = join(workspace, "main");
    const bin = join(workspace, "bin");
    const status = join(workspace, "status.json");
    const body = join(workspace, "created-pr.md");
    const report = join(workspace, "report.md");
    const git = (cwd, ...args) => execFileSync("git", args, { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
    git(workspace, "init", "--quiet", "--bare", "--initial-branch=main", origin);
    git(workspace, "clone", "--quiet", origin, main);
    await mkdir(join(main, "docs"));
    await writeFile(join(main, "docs", "existing.md"), "existing");
    git(main, "add", ".");
    git(main, "-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "--quiet", "-m", "Seed main");
    git(main, "push", "--quiet", "origin", "main");
    const mainSha = git(origin, "rev-parse", "main");

    await mkdir(bin);
    await writeFile(join(bin, "gh"), `#!/usr/bin/env bash
set -euo pipefail
case "$1 $2" in
  "pr list") if [[ -e "$MOCK_STATUS" ]]; then cat "$MOCK_STATUS"; fi ;;
  "auth setup-git") ;;
  "pr create")
    [[ ! -e "$MOCK_PR_BODY" ]]
    case " $* " in *" --draft "*) ;; *) exit 1 ;; esac
    while [[ "$1" != "--body-file" ]]; do shift; done
    cp "$2" "$MOCK_PR_BODY"
    ;;
  *) exit 1 ;;
esac
`);
    await chmod(join(bin, "gh"), 0o755);

    const publish = (name) => {
      const checkout = join(workspace, name);
      git(workspace, "clone", "--quiet", origin, checkout);
      execFileSync("bash", [publisher, report], {
        cwd: checkout,
        env: { ...process.env, PATH: `${bin}${delimiter}${process.env.PATH}`, GITHUB_REPOSITORY: "owner/repo", MOCK_STATUS: status, MOCK_PR_BODY: body },
        stdio: ["ignore", "pipe", "pipe"],
      });
    };

    await writeFile(report, "First review\n");
    publish("first");
    const first = git(origin, "rev-parse", branch);
    assert.equal(git(origin, "diff", "--name-only", "main", branch), reviewPath);
    assert.match(await readFile(body, "utf8"), /on behalf of Frank/);

    const url = "https://github.com/owner/repo/pull/1";
    await writeFile(status, JSON.stringify({ url, isDraft: true }));
    await writeFile(report, "New findings\n");
    publish("update");
    const updated = git(origin, "rev-parse", branch);
    assert.notEqual(updated, first);
    assert.equal(git(origin, "rev-parse", `${branch}^`), first);
    assert.equal(git(origin, "show", `${branch}:${reviewPath}`), "New findings");
    publish("same");
    assert.equal(git(origin, "rev-parse", branch), updated);

    await writeFile(status, JSON.stringify({ url, isDraft: false }));
    await writeFile(report, "A further finding\n");
    publish("ready");
    assert.equal(git(origin, "rev-parse", branch), updated);
    assert.equal(git(origin, "rev-parse", "main"), mainSha);
  });

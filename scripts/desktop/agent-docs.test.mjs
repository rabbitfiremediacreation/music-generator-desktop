import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const tracked = new Set(execFileSync("git", ["ls-files", "-z"], { cwd: root, encoding: "utf8" }).split("\0"));

/** Resolves the relative Markdown links of a file to paths in the repository. */
async function linkedFiles(file) {
  const markdown = await readFile(path.join(root, file), "utf8");
  return [...markdown.matchAll(/\]\(([^)\s#]+)[^)]*\)/g)]
    .map(([, target]) => target)
    .filter(target => !/^[a-z]+:/i.test(target))
    .map(target => path.posix.join(path.posix.dirname(file), target));
}

test("the agent instructions only link to files in Git, so an ignored skill cannot go missing", async () => {
  const skills = [...tracked].filter(file => /^\.agents\/skills\/[^/]+\/SKILL\.md$/.test(file));
  for (const file of ["AGENTS.md", "docs/branches-and-releases.md", ...skills]) {
    for (const target of await linkedFiles(file)) assert.ok(tracked.has(target), `${file} links to ${target}`);
  }
});

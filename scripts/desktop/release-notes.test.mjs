import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { appcastXml, macUpdateRelease } from "./macos-updater.mjs";
import { offerMacBuild } from "./preview-feed-fixture.mjs";
import { collectChanges, mergeReleaseNotes, parseCommits, previousRelease, renderNotes } from "./release-notes.mjs";

const repository = "owner/desktop";
const head = "c".repeat(40);
const base = "d".repeat(40);
const release = (tag_name, prerelease, draft = false) => ({ tag_name, draft, prerelease });

test("uses the previous published ancestor from the same stream, then Stable", async () => {
  const releases = [
    release("develop-13", true),
    release("develop-12", true),
    release("daily-11", true),
    release("develop-10", true, true),
    release("develop-9", true),
    release("develop-8", true),
    release("v0.2.0", false),
    release("v0.1.9", false),
  ];
  const ancestors = new Set(["develop-12", "daily-11", "develop-8", "v0.1.9"]);
  const isAncestor = tag => ancestors.has(tag);
  assert.equal(await previousRelease(releases, "develop-12", isAncestor), "develop-8");
  assert.equal(await previousRelease(releases, "daily-11", isAncestor), "v0.1.9");
  assert.equal(await previousRelease(releases, "v0.3.0", isAncestor), "v0.1.9");
});

test("lists pull requests of an integration branch after the commits on main and none of them twice", () => {
  const record = (sha, title, body = "") => `${sha}\x1f${title}\x1f${body}\0`;
  const main = record("a", "Merge pull request #30 from integration", "Bundle\n") + record("b", "Merge pull request #12 from feature");
  const pulls = record("a", "Merge pull request #30 from integration", "Bundle\n") + record("c", "Merge pull request #21 from voices");
  assert.deepEqual(parseCommits(main, pulls), [
    { sha: "a", title: "Merge pull request #30 from integration", body: "Bundle\n" },
    { sha: "b", title: "Merge pull request #12 from feature", body: "" },
    { sha: "c", title: "Merge pull request #21 from voices", body: "" },
  ]);
  assert.deepEqual(parseCommits("", ""), []);
});

test("links PR titles, direct commit subjects and local issues safely in Markdown and Sparkle", async () => {
  const commits = [
    { title: "Merge pull request #12 from feature", body: "", sha: "a".repeat(40) },
    { title: "Fix audio export (#12)", body: "", sha: "b".repeat(40) },
    { title: "Tweak cache (#41)", body: "See #42 and owner/other#99", sha: head },
  ];
  const fetchedIssues = [];
  const changes = await collectChanges(commits, {
    pull: async number => number === 12 ? {
      title: "Fix <script> & [export]",
      body: "Closes #40, see #43",
      closingIssuesReferences: [
        { number: 39, url: "https://github.com/owner/desktop/issues/39" },
        { number: 99, url: "https://github.com/owner/other/issues/99" },
      ],
    } : null,
    issue: async number => {
      fetchedIssues.push(number);
      return { title: `Issue ${number} ]]> <img>`, pull_request: number === 43 ? {} : undefined };
    },
  }, repository);
  assert.deepEqual(fetchedIssues, [39, 40, 43, 41, 42]);
  assert.deepEqual(changes.map(change => change.path), ["pull/12", `commit/${head}`]);
  assert.deepEqual(changes[0].related.map(issue => issue.number), [39, 40]);

  const notes = renderNotes(repository, head, { tag: "develop-10", sha: base }, changes);
  for (const note of [notes.markdown, notes.html]) {
    assert(note.includes("https://github.com/owner/desktop/pull/12"));
    assert(note.includes(`https://github.com/owner/desktop/commit/${head}`));
    assert(note.includes("https://github.com/owner/desktop/issues/39"));
    assert(note.includes("https://github.com/owner/desktop/issues/41"));
    assert(note.includes(`https://github.com/owner/desktop/compare/${base}...${head}`));
    assert(!note.includes("/issues/43"));
    assert(!note.includes("<script>"));
    assert(!note.includes("]]>"));
  }
  assert(notes.markdown.includes("Fix &lt;script&gt; &amp; \\[export\\]"));
  const settings = macUpdateRelease({ MUSIC_GENERATOR_REQUIRE_NOTARIZATION: "true", MUSIC_GENERATOR_UPDATE_BUILD: "develop-12" }, "0.2.0");
  assert(appcastXml(settings, "fixture.zip", "14.0", "signature", 42, notes.html)
    .includes(`<description><![CDATA[${notes.html}]]></description>`));
});

test("refreshes the generated Stable notes without duplicating or replacing handwritten text", () => {
  const manual = "## Maintainer notes\n\nImportant compatibility details.\n";
  const markdown = renderNotes(repository, head, { tag: "v0.2.0", sha: base }, []).markdown;
  const original = mergeReleaseNotes(manual, markdown);
  assert(original.startsWith(manual));
  assert(original.includes("No source changes"));
  assert.equal(mergeReleaseNotes(original, markdown), original);
  const edited = mergeReleaseNotes(original + "\nManual follow-up.\n", "## Updated notes");
  assert(edited.includes("## Updated notes"));
  assert(edited.endsWith("Manual follow-up.\n"));
  assert(!edited.includes("No source changes"));
});

/** Generates the notes of a Develop build in a new repository; `history` creates its commits and tags.
 * `offered` is the build of the Sparkle feed. */
async function generateDevelopNotes(t, { run, releases, history, offered }) {
  const directory = await mkdtemp(path.join(tmpdir(), "release-notes-test-"));
  t.after(() => rm(directory, { recursive: true, force: true }));
  const git = (...args) => execFileSync("git", ["-c", "user.name=Test", "-c", "user.email=test@example.com", ...args],
    { cwd: directory, encoding: "utf8" }).trim();
  git("init", "--quiet");
  history({ git, merge: number => git("commit", "--quiet", "--allow-empty", "-m", `Merge pull request #${number} from owner/topic`) });

  if (offered) offerMacBuild(directory, "develop", offered);

  await writeFile(path.join(directory, "releases.json"), JSON.stringify([releases]));
  await writeFile(path.join(directory, "gh"), `#!/bin/sh
case "$1 $2" in
  "api --paginate") cat releases.json ;;
  "pr view") echo "{\\"title\\":\\"Change $3\\",\\"body\\":\\"\\",\\"state\\":\\"MERGED\\",\\"closingIssuesReferences\\":[]}" ;;
  *) exit 1 ;;
esac
`, { mode: 0o755 });
  execFileSync(process.execPath, [fileURLToPath(new URL("./release-notes.mjs", import.meta.url)), "generate", "notes"], {
    cwd: directory,
    env: {
      ...process.env,
      PATH: `${directory}${path.delimiter}${process.env.PATH}`,
      GITHUB_REPOSITORY: repository,
      GITHUB_SHA: git("rev-parse", "HEAD"),
      GITHUB_RUN_NUMBER: String(run),
      UPDATE_STREAM: "develop",
      RELEASE_TAG: "",
    },
  });
  const [page, feed] = await Promise.all(["md", "html"].map(type => readFile(path.join(directory, "notes", `release-notes.${type}`), "utf8")));
  return { page, feed };
}

test("the next Develop build also lists the merges of a cancelled one", { skip: process.platform === "win32" }, async t => {
  const { page, feed } = await generateDevelopNotes(t, {
    run: 12,
    releases: [release("develop-11", true, true), release("develop-10", true)],
    history({ git, merge }) {
      merge(1);
      git("tag", "develop-10");
      merge(2);
      merge(3);
    },
  });
  for (const notes of [page, feed]) {
    assert.match(notes, /Changes since develop-10/);
    assert.match(notes, /Change 2/);
    assert.match(notes, /Change 3/);
    assert.doesNotMatch(notes, /Change 1\b/);
  }
});

test("Macs also get the notes of a build that lacked its macOS package", { skip: process.platform === "win32" }, async t => {
  const { page, feed } = await generateDevelopNotes(t, {
    run: 12,
    offered: 10,
    releases: [release("develop-11", true), release("develop-10", true)],
    history({ git, merge }) {
      merge(1);
      git("tag", "develop-10");
      merge(2);
      git("tag", "develop-11");
      merge(3);
    },
  });
  assert.match(page, /Changes since develop-11/);
  assert.doesNotMatch(page, /Change 2/);
  assert.match(feed, /Changes since develop-10/);
  for (const change of ["Change 2", "Change 3"]) assert(feed.includes(change), change);
  assert.doesNotMatch(feed, /Change 1\b/);
});

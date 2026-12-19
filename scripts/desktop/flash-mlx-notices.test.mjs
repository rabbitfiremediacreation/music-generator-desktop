import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { collectNotices } from "./flash-mlx-notices.mjs";

test("notices cover linked packages and C++ sources, but no build tools and no GPL choice", async t => {
  const root = await mkdtemp(path.join(tmpdir(), "flash-notices-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const put = async (folder, name, text) => {
    await mkdir(path.join(root, folder), { recursive: true });
    await writeFile(path.join(root, folder, name), text);
  };
  await put("app", "Cargo.toml", "");
  await put("linked", "LICENSE-MIT", "linked terms");
  await put("linked", "LICENSE-GPL-3.0", "gpl terms");
  await put("tool", "LICENSE", "tool terms");
  await put("mlx-src", "LICENSE", "mlx terms");
  const item = name => ({ id: name, name, version: "1.0.0", license: "MIT", repository: null, manifest_path: path.join(root, name, "Cargo.toml") });
  const metadata = {
    packages: ["app", "linked", "tool"].map(item),
    resolve: { root: "app", nodes: [
      { id: "app", deps: [{ pkg: "linked", dep_kinds: [{ kind: null }] }, { pkg: "tool", dep_kinds: [{ kind: "build" }] }] },
      { id: "linked", deps: [] }, { id: "tool", deps: [] },
    ] },
  };
  const text = await collectNotices(metadata, [path.join(root, "mlx-src")]);
  assert.match(text, /linked 1\.0\.0 \(MIT\)\n\nlinked terms/);
  assert.match(text, /mlx\n\nmlx terms/);
  assert.doesNotMatch(text, /tool|gpl terms/);
});

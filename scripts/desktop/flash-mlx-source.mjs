import { readFile, rm, mkdir, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { hash, root, run } from "./native-build.mjs";

const crate = path.join(root, "engines/flash-mlx");
const repository = "https://github.com/ml-explore/mlx.git";
/** MLX v0.32.5, the version the official runtime installs. */
export const mlxCommit = "cfc675e9e59cb6ee29a647cf8fe87ef844eff879";
/** Adds the two call signatures of MLX 0.32.2 that mlx-c 0.7.0 uses. */
export const mlxPatch = path.join(crate, "mlx/mlx-c-0.7.0.patch");
export const mlxSource = path.join(crate, "target/mlx-source");

/** Put the pinned and patched MLX source where the crate's CMake toolchain file expects it. */
export async function prepareMlxSource() {
  const stamp = path.join(mlxSource, ".flash-mlx");
  const wanted = `${mlxCommit} ${await hash(mlxPatch)}\n`;
  if (await readFile(stamp, "utf8").catch(() => "") === wanted) return;
  await rm(mlxSource, { recursive: true, force: true });
  await mkdir(mlxSource, { recursive: true });
  const git = args => run("git", args, { cwd: mlxSource });
  await git(["init", "--quiet"]);
  await git(["fetch", "--quiet", "--depth", "1", repository, mlxCommit]);
  await git(["-c", "advice.detachedHead=false", "checkout", "--quiet", "FETCH_HEAD"]);
  await git(["apply", mlxPatch]);
  await writeFile(stamp, wanted);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await prepareMlxSource();

import { run } from "./native-build.mjs";

/** Fetch exactly one pinned revision without tags or history. */
export async function checkoutRevision(destination, repository, revision) {
  await run("git", ["init", "--quiet", destination]);
  await run("git", ["fetch", "--depth", "1", "--no-tags", repository, revision], { cwd: destination });
  await run("git", ["checkout", "--quiet", "--detach", "FETCH_HEAD"], { cwd: destination });
}

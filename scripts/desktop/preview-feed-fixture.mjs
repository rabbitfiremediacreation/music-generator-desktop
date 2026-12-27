import { execFileSync } from "node:child_process";
import { previewFeedBranch } from "./macos-updater.mjs";

/** Points the fetched Sparkle feed of a test repository at a build, like publish-stream-macos.mjs does on GitHub. */
export function offerMacBuild(directory, stream, run) {
  const git = (args, input) => execFileSync("git", ["-c", "user.name=Test", "-c", "user.email=test@example.com", ...args],
    { cwd: directory, encoding: "utf8", input }).trim();
  const blob = git(["hash-object", "-w", "--stdin"], `${run}\n`);
  const tree = git(["mktree"], `100644 blob ${blob}\tbuild.txt\n`);
  git(["update-ref", `refs/remotes/origin/${previewFeedBranch(stream)}`, git(["commit-tree", tree, "-m", "Feed"])]);
}

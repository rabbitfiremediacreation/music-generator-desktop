import { expect, it } from "vitest";
import type { DownloadProgress } from "../types";
import { overallProgress, trackDownload, type Downloads } from "./download-progress";

const event = (file: string, downloaded: number, total: number, phase: DownloadProgress["phase"] = "downloading"): DownloadProgress =>
  ({ file, phase, downloaded, total, bytes_per_second: 0 });
const track = (...events: DownloadProgress[]) => events.reduce<Downloads>(trackDownload, {});

it("adds up files that load at the same time", () => {
  const files = track(event("lm", 1, 40), event("vae", 2, 10), event("lm", 5, 40));
  expect(overallProgress(files, 100)).toEqual({ phase: "downloading", downloaded: 7, total: 100 });
});

it("counts a verified file as complete and ignores files that were already there", () => {
  const files = track(event("lm", 1, 40), event("vae", 10, 10), event("vae", 3, 10, "verifying"), event("old", 1, 9, "verifying"));
  expect(overallProgress(files, 0)).toEqual({ phase: "downloading", downloaded: 11, total: 50 });
});

it("reports verification once everything is downloaded", () => {
  expect(overallProgress(track(event("lm", 39, 40), event("lm", 0, 40, "verifying")), 40)?.phase).toBe("verifying");
  expect(overallProgress({}, 40)).toBeNull();
});

import { expect, it } from "vitest";
import { downloadName, overallProgress } from "./download-progress";
import type { DownloadProgress } from "./types";

const transfer = (values: Partial<DownloadProgress>): DownloadProgress =>
  ({ file: "model.gguf", files: 1, phase: "downloading", downloaded: 0, total: 0, bytes_per_second: 0, ...values });

it("adds up transfers that load at the same time", () => {
  const engine = transfer({ file: "engine.zip", downloaded: 10, total: 100, bytes_per_second: 2 });
  const models = transfer({ files: 3, downloaded: 30, total: 300, bytes_per_second: 4 });
  expect(overallProgress([engine, models])).toEqual({ ...engine, files: 4, downloaded: 40, total: 400, bytes_per_second: 6 });
});

it("shows downloads before checks and installations", () => {
  const loading = transfer({ downloaded: 1, total: 2 });
  const checking = transfer({ phase: "verifying", downloaded: 5, total: 9 });
  const installing = transfer({ phase: "installing" });
  expect(overallProgress([installing, checking, loading])).toBe(loading);
  expect(overallProgress([installing, checking])).toBe(checking);
  expect(overallProgress([])).toBeUndefined();
});

it("names a single file and counts several", () => {
  const t = (key: string, count: number) => `${key}:${count}`;
  expect(downloadName(transfer({}), t)).toBe("model.gguf");
  expect(downloadName(transfer({ files: 4 }), t)).toBe("download_files:4");
});

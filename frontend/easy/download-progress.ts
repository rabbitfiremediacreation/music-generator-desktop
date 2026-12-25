import type { DownloadProgress } from "../types";

export type Downloads = Readonly<Record<string, DownloadProgress>>;

/** Remember the latest state per file. A file that is being verified after its download counts as complete. */
export function trackDownload(files: Downloads, next: DownloadProgress): Downloads {
  if (next.phase === "downloading") return { ...files, [next.file]: next };
  const known = files[next.file];
  return known ? { ...files, [next.file]: { ...known, downloaded: known.total } } : files;
}

/** One progress for files that load at the same time. `expected` covers files that have not started yet. */
export function overallProgress(files: Downloads, expected: number): Omit<DownloadProgress, "file" | "bytes_per_second"> | null {
  const entries = Object.values(files);
  if (!entries.length) return null;
  const sum = (key: "downloaded" | "total") => entries.reduce((bytes, file) => bytes + file[key], 0);
  const loading = entries.some(file => file.downloaded < file.total);
  return { phase: loading ? "downloading" : "verifying", downloaded: sum("downloaded"), total: Math.max(expected, sum("total")) };
}

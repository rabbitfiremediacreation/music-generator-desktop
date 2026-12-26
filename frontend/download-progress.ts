import type { DownloadProgress } from "./types";

const phases = ["downloading", "verifying", "installing"] as const;

/** One progress for transfers that run side by side. The backend already adds up the files of each one. */
export function overallProgress(transfers: DownloadProgress[]): DownloadProgress | undefined {
  const phase = phases.find(phase => transfers.some(transfer => transfer.phase === phase));
  const [first, ...others] = transfers.filter(transfer => transfer.phase === phase);
  return others.reduce((sum, next) => ({
    ...sum,
    files: sum.files + next.files,
    downloaded: sum.downloaded + next.downloaded,
    total: sum.total + next.total,
    bytes_per_second: sum.bytes_per_second + next.bytes_per_second,
  }), first);
}

/** The name of a single file. Several files only show their number, so the text stays calm. */
export function downloadName({ file, files }: DownloadProgress, t: (key: string, count: number) => string) {
  return files > 1 ? t("download_files", files) : file;
}

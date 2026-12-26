import { useQuery } from "@tanstack/react-query";
import { GenerationProgress } from "../../GenerationActivity";
import { progressText } from "../../progress";
import type { JobProgress } from "../../types";
import { queryKeys, queueQuery } from "../data";
import { useI18n } from "../i18n";

/** Use the queue snapshot until the first live update for this job arrives. */
export function useJobProgress(id: string, snapshot?: JobProgress | null) {
  const live = useQuery({
    queryKey: queryKeys.progress, queryFn: async (): Promise<Record<string, JobProgress>> => ({}),
    enabled: false, select: jobs => jobs[id],
  }).data;
  return live ?? (snapshot?.job_id === id ? snapshot : undefined);
}

/**
 * Reports whether any queued audio job runs (`active`) and whether that job is a song (`generating`),
 * so track separations and exports keep the UI busy without being announced as music generation.
 * A training shows its own progress (`training`).
 */
export function useGenerationStatus() {
  const queue = useQuery(queueQuery()).data;
  const live = useQuery<Record<string, JobProgress>>({ queryKey: queryKeys.progress, queryFn: async () => ({}), enabled: false }).data;
  const running = queue?.running?.[0];
  const song = queue?.running?.find(job => job.kind === "song" || job.kind === "quality");
  const latest = Object.values(live ?? {}).reduce<JobProgress | undefined>((current, value) =>
    !current || value.sequence > current.sequence ? value : current, undefined);
  const progress = latest ?? (song && queue?.progress?.job_id === song.id ? queue.progress : undefined);
  const training = running?.kind === "training";
  return { active: Boolean(running || progress), generating: !training && Boolean(song || progress), training, progress };
}

export function GenerationStatus({ className, wave }: { className?: string; wave?: boolean }) {
  const { t } = useI18n();
  const { generating, training, progress } = useGenerationStatus();
  if (!generating && !training) return null;
  const label = t(training ? "queue_training" : "desktop_progress_generation");
  return <GenerationProgress className={className} wave={wave} label={label} progress={progress} remainingLabel={t("desktop_progress_remaining")}
    details={progress ? progressText(progress, t) : label} />;
}

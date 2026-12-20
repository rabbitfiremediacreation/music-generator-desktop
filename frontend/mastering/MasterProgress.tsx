import { ActivityProgress } from "../GenerationActivity";
import { useJobProgress } from "../react/generation/GenerationStatus";
import { useI18n } from "../react/i18n";
import type { SongMaster } from "./types";

/** The step that a master in progress has reached. Only rendering can tell how far it is. */
export function MasterProgress({ master }: { master: SongMaster }) {
  const { t } = useI18n(), progress = useJobProgress(master.id), step = t(`master_${master.status}`);
  if (master.status === "queued") return <p className="small" role="status">{step}</p>;
  return <div className="master-progress">
    <span className="sr-only" role="status">{step}</span>
    <ActivityProgress label={t("queue_master")} details={step} value={master.status === "rendering" ? progress?.overall_percent : undefined} />
  </div>;
}

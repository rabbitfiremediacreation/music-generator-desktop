import { useI18n } from "../react/i18n";
import { Issues } from "./Issues";
import type { Dataset, Recording } from "./types";

/** From this number on, the backend proposes recordings for the listening test. */
const PROPOSES_SPLIT = 5;
const isOpen = ({ issues, clips }: Recording) => issues.length > 0 || clips.some(clip => clip.issues.length > 0);

/** Whether the dataset can be trained, and how much is left to do. */
export function Readiness({ dataset: { recordings, issues, ready } }: { dataset: Dataset }) {
  const { t } = useI18n(), open = recordings.filter(isOpen).length;
  return <section className="training-readiness" aria-live="polite">
    <strong className="training-state" data-ready={ready}>{t(ready ? "training_ready" : "training_unfinished")}</strong>
    {open > 0 && <span>{t("training_open_points", open, recordings.length)}</span>}
    <Issues issues={issues} />
    {recordings.length > 0 && recordings.length < PROPOSES_SPLIT && <p className="small">{t("training_few")}</p>}
  </section>;
}

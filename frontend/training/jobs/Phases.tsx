import { useJobProgress } from "../../react/generation/GenerationStatus";
import { useI18n } from "../../react/i18n";
import { workTime } from "./format";
import { phases, type Job } from "./types";

/** The three parts of a training, each with its own progress. Only the last one can be estimated. */
export function Phases({ job: { id, phase, completed, total } }: { job: Job }) {
  const { t, language } = useI18n(), number = new Intl.NumberFormat(language);
  const remaining = useJobProgress(id)?.estimated_remaining_seconds;
  const current = phases.indexOf(phase ?? "prepare");
  return <ol className="training-phases">
    {phases.map((name, index) => {
      const label = t(`training_phase_${name}`), running = index === current;
      const value = running ? (total ? completed : undefined) : index < current ? 1 : 0;
      return <li key={name} aria-current={running ? "step" : undefined}>
        <span>{label}</span>
        <progress className="song-activity-meter" aria-label={label} max={running && total ? total : 1} value={value} />
        <span className="small">
          {running && total > 0 && `${number.format(completed)} / ${number.format(total)}`}
          {running && name === "train" && remaining ? ` · ${t("desktop_progress_remaining")} ≈ ${workTime(remaining)}` : ""}
        </span>
      </li>;
    })}
  </ol>;
}

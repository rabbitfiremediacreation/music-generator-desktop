import { useState } from "react";
import { useI18n } from "../../react/i18n";
import type { Job } from "../jobs/types";
import { ComparisonForm } from "./ComparisonForm";
import { ComparisonResults } from "./ComparisonResults";
import "./adapters.css";

/** Compare the adapters of a training by ear. The form gives way to the pieces once they are queued. */
export function Comparison({ job, dataset, active }: { job: Job; dataset: string; active: boolean }) {
  const { t } = useI18n(), made = job.samples.length > 0;
  const [open, setOpen] = useState(made), [renewing, setRenewing] = useState(false);
  return <details className="training-comparison" open={open} onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>{t("training_compare")}</summary>
    {open && <div className="training-comparison-content">
      {made && <ComparisonResults job={job} dataset={dataset} active={active} renewing={renewing} onRenew={() => setRenewing(!renewing)} />}
      {(!made || renewing) && <ComparisonForm job={job} onQueued={() => setRenewing(false)} />}
    </div>}
  </details>;
}

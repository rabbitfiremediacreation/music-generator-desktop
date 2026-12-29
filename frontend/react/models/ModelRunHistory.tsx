import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import { profileKey } from "../../creator-models";
import { audioTime } from "../../song-result";
import type { ModelRunLength, ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { ModelReportDialog } from "./ModelReportDialog";

/** Show what the local run records say about this model on this computer. */
export function ModelRunHistory({ selection }: { selection: ModelSelection }) {
  const { t } = useI18n();
  const [reported, setReported] = useState<ModelSelection | null>(null);
  const runs = useQuery({ queryKey: ["model-runs"], queryFn: backend.modelRuns, networkMode: "always", retry: false, staleTime: 0 });
  const summary = runs.data?.find(run => profileKey(run.selection) === profileKey(selection));
  if (!summary && !reported) return null;
  const { completed, out_of_memory } = summary ?? {};
  const result = (key: string, { duration_seconds }: ModelRunLength) =>
    duration_seconds === null ? t(key) : t(`${key}_length`, audioTime(duration_seconds));
  return <>
    {summary && <section className="model-run-history" aria-label={t("run_heading")}>
      <h5>{t("run_heading")}</h5>
      {completed && <p><span className="model-badge is-installed">{result("run_completed", completed)}</span></p>}
      {out_of_memory && <p><span className="model-badge is-missing-memory">{result("run_memory", out_of_memory)}</span></p>}
      {!completed && !out_of_memory && <p className="small">{t("run_unfinished")}</p>}
      <button type="button" className="sek" onClick={() => setReported(selection)}>{t("run_report")}</button>
    </section>}
    {reported && <ModelReportDialog selection={reported} onClose={() => setReported(null)} />}
  </>;
}

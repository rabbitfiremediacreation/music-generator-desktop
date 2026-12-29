import { useId, useState } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import { openUrl } from "@tauri-apps/plugin-opener";
import { backend } from "../../backend";
import { compatibilityIssueUrl } from "../../compatibility-report";
import { modelErrorText } from "../../expert-mode";
import type { ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { ModelPickerDialog } from "./ModelPickerDialog";

/** Show the complete report first. Nothing leaves the app until the user opens GitHub with it. */
export function ModelReportDialog({ selection, onClose }: { selection: ModelSelection; onClose: () => void }) {
  const { t } = useI18n();
  const noticeId = useId();
  const [edited, setEdited] = useState<string>();
  const report = useQuery({
    queryKey: ["model-report", selection], queryFn: () => backend.modelRunReport(selection),
    networkMode: "always", retry: false, gcTime: 0, refetchOnWindowFocus: false,
  });
  const copy = useMutation({ mutationFn: (text: string) => navigator.clipboard.writeText(text), networkMode: "always" });
  const open = useMutation({ mutationFn: (url: string) => openUrl(url), networkMode: "always" });
  const text = edited ?? report.data ?? "";
  const url = compatibilityIssueUrl(text);
  const empty = !text.trim();
  return <ModelPickerDialog title={t("report_title")} onClose={onClose}>
    <div className="model-report">
      <p>{t("report_intro")}</p>
      {report.error && <p role="alert" className="setup-error">{modelErrorText(report.error, t)}</p>}
      <label className="field"><span className="lbl">{t("report_text")}</span>
        <textarea rows={14} spellCheck={false} value={text} disabled={!report.data} onChange={event => { copy.reset(); setEdited(event.target.value); }} />
      </label>
      <p className="small">{t("report_private")}</p>
      <p id={noticeId} className="model-report-notice" role="note">{t("report_notice")}</p>
      {!url && <p role="alert" className="setup-error">{t("report_too_long")}</p>}
      {open.error && <p role="alert" className="setup-error">{modelErrorText(open.error, t)}</p>}
      <div className="submit">
        {copy.status !== "idle" && !copy.isPending && <span className="small" role="status">{t(copy.isSuccess ? "run_report_copied" : "run_report_copy_failed")}</span>}
        <button type="button" className="sek" disabled={empty} onClick={() => copy.mutate(text)}>{t("run_report_copy")}</button>
        <button type="button" className="aktion" aria-describedby={noticeId} disabled={empty || !url} onClick={() => url && open.mutate(url)}>{t("report_open")}<span aria-hidden="true"> ↗</span></button>
      </div>
    </div>
  </ModelPickerDialog>;
}

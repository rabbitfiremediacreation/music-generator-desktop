import { useState } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import { openUrl } from "@tauri-apps/plugin-opener";
import { backend } from "../../backend";
import { ISSUES_URL, NEW_ISSUE_URL, PROJECT_URL } from "../../project-links";
import { useI18n } from "../i18n";

/** Builds a template for a GitHub issue and saves logs. The user reads, copies and submits it; the app sends nothing. */
export function ReportSettings({ active, onError }: { active: boolean; onError: (error: unknown) => void }) {
  const { t } = useI18n();
  const [problem, setProblem] = useState("");
  const [steps, setSteps] = useState("");
  const [copied, setCopied] = useState<{ template: string; done: boolean }>();
  // Read again on every visit, because settings or errors may have changed since.
  const report = useQuery({ queryKey: ["problem-report"], queryFn: backend.problemReport, enabled: active,
    staleTime: 0, gcTime: 0, retry: false, networkMode: "always", refetchOnWindowFocus: false });
  const logs = useMutation({ mutationFn: () => backend.saveProblemLogs(t("report_logs_save")), networkMode: "always", onError });
  const facts = report.isError ? t("report_failed") : report.data;
  const template = facts === undefined ? undefined : [
    [t("report_problem"), problem.trim() || t("report_empty")],
    [t("report_steps"), steps.trim() || t("report_empty")],
    [t("report_computer"), facts],
  ].map(([heading, text]) => `### ${heading}\n\n${text}`).join("\n\n");

  async function copy(text: string) {
    try { await navigator.clipboard.writeText(text); setCopied({ template: text, done: true }); }
    catch { setCopied({ template: text, done: false }); }
  }
  const link = (label: string, url: string) => <button type="button" className="sek settings-link-button"
    onClick={() => void openUrl(url).catch(onError)}>{t(label)}<span aria-hidden="true">↗</span></button>;

  return <div className="problem-report">
    <div className="settings-section">
      <h4>{t("report_describe")}</h4>
      <p className="small">{t("report_describe_hint")}</p>
      {link("report_issues", ISSUES_URL)}
      <label className="field"><span className="lbl">{t("report_problem")}</span>
        <textarea rows={4} value={problem} onChange={event => setProblem(event.target.value)} /></label>
      <label className="field"><span className="lbl">{t("report_steps")}</span>
        <textarea rows={3} value={steps} onChange={event => setSteps(event.target.value)} /></label>
    </div>
    <div className="settings-section">
      <h4>{t("report_copy_title")}</h4>
      <p className="small">{t("report_copy_hint")}</p>
      {report.isError && <div role="alert"><p className="small err">{t("report_failed")}</p>
        <button type="button" className="sek" onClick={() => void report.refetch()}>{t("settings_retry")}</button></div>}
      {template === undefined ? <p className="small" role="status">{t("report_loading")}</p>
        : <pre tabIndex={0} role="region" aria-label={t("report_preview")}>{template}</pre>}
      <button type="button" className="aktion" disabled={template === undefined || report.isFetching}
        onClick={() => { if (template !== undefined) void copy(template); }}>{t("report_copy")}</button>
      {copied && copied.template === template && <p className={`small${copied.done ? "" : " err"}`} role={copied.done ? "status" : "alert"}>
        {t(copied.done ? "report_copied" : "report_copy_failed")}</p>}
    </div>
    <div className="settings-section">
      <h4>{t("report_open_title")}</h4>
      <p className="small">{t("report_open_hint")}</p>
      <div className="problem-report-links">{link("report_new_issue", NEW_ISSUE_URL)}{link("report_project", PROJECT_URL)}</div>
      <p className="small">{t("report_agent")}</p>
    </div>
    <div className="settings-section">
      <h4>{t("report_logs_title")}</h4>
      <p className="small">{t("report_logs_hint")}</p>
      <p id="reportLogsWarning" className="small"><strong>{t("report_logs_warning")}</strong></p>
      <button type="button" className="sek" aria-describedby="reportLogsWarning" disabled={logs.isPending}
        onClick={() => logs.mutate()}>{t("report_logs_save")}</button>
      {logs.data && <p className="small" role="status">{t("report_logs_saved")}</p>}
    </div>
  </div>;
}

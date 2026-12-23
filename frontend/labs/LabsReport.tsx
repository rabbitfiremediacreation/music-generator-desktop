import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useI18n } from "../react/i18n";
import { labsReportQuery, type LabsEngine } from "./api";
import { labsText } from "./messages";

/** Shows the whole report before the user copies it. Nothing is sent. */
export function LabsReport({ engine }: { engine: LabsEngine }) {
  const text = labsText(engine, useI18n().language);
  const report = useQuery(labsReportQuery(engine)).data;
  const [copied, setCopied] = useState<{ report: string; done: boolean }>();
  if (!report) return null;
  async function copy(report: string) {
    try { await navigator.clipboard.writeText(report); setCopied({ report, done: true }); }
    catch { setCopied({ report, done: false }); }
  }
  return <details className="labs-details">
    <summary>{text.report}</summary>
    <p className="small">{text.report_hint}</p>
    <pre lang="en" tabIndex={0} role="region" aria-label={text.report}>{report}</pre>
    <button type="button" className="sek" onClick={() => void copy(report)}>{text.report_copy}</button>
    {copied?.report === report && <span className="small" role="status">{copied.done ? text.report_copied : text.report_copy_failed}</span>}
  </details>;
}

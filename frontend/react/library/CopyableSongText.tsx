import { useEffect, useId, useState } from "react";
import { useI18n } from "../i18n";

/** Copy the full text on activation while keeping ordinary text selection available. */
export function CopyableSongText({ text, label, copied }: { text: string; label: string; copied: string }) {
  const { t } = useI18n(), id = useId();
  const [status, setStatus] = useState<"copied" | "failed">();
  useEffect(() => {
    if (!status) return;
    const timer = setTimeout(() => setStatus(undefined), 2000);
    return () => clearTimeout(timer);
  }, [status]);
  async function copy() {
    try { await navigator.clipboard.writeText(text); setStatus("copied"); }
    catch { setStatus("failed"); }
  }
  return <div className="song-copy">
    <pre className="lyr" role="button" aria-label={label} aria-describedby={id} title={label} tabIndex={0}
      onClick={event => {
        const selection = window.getSelection();
        if (selection && !selection.isCollapsed && event.currentTarget.contains(selection.anchorNode)) return;
        void copy();
      }}
      onKeyDown={event => {
        if (event.key !== "Enter" && event.key !== " ") return;
        event.preventDefault();
        if (!event.repeat) void copy();
      }}><span id={id}>{text}</span></pre>
    <span className="song-copy-indicator" role="status">
      {status ? status === "copied" ? copied : t("song_copy_failed") :
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" aria-hidden="true">
          <rect x="8" y="8" width="13" height="13" rx="2" /><path d="M5 16a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2" />
        </svg>}
    </span>
  </div>;
}

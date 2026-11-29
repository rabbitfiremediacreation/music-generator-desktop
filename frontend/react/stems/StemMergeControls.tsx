import { useI18n } from "../i18n";
import type { useStemMerge } from "./useStemMerge";

export function StemMergeControls({ merge, close, apply }: {
  merge: ReturnType<typeof useStemMerge>; close: () => void; apply: () => void;
}) {
  const { t } = useI18n();
  const selection = merge.selection;
  if (!selection) return null;
  return <section className="mixer-merge" role="group" aria-label={t(selection.mode === "cleanup" ? "stem_cleanup" : "stem_merge_tracks")}>
    <div className="stem-row">
      <label className="field">{t("stem_merge_name")}
        <input maxLength={80} value={selection.name} disabled={merge.busy} onChange={event => merge.rename(event.target.value)} />
      </label>
      <button className="sek mini" type="button" disabled={merge.busy} onClick={() => merge.selectAll(true)}>{t("stem_select_all")}</button>
      <button className="sek mini" type="button" disabled={merge.busy} onClick={() => merge.selectAll(false)}>{t("stem_select_none")}</button>
      <span className="small">{merge.count} {t("stem_merge_selected")}</span>
      <button className="aktion" type="button" disabled={merge.busy || !merge.canApply} onClick={apply}>{t("stem_merge_apply")}</button>
      <button className="sek mini" type="button" disabled={merge.busy} onClick={close}>{t("cancel")}</button>
    </div>
    {merge.busy
      ? <p className="small" role="status">{t("stem_merging")}</p>
      : <p className="small">{t(selection.mode === "cleanup" ? "stem_cleanup_hint" : "stem_merge_hint")}</p>}
    {merge.error && <p className="err" role="alert">{merge.error}</p>}
  </section>;
}

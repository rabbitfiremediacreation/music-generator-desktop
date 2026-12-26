import { useI18n } from "../i18n";

/** Says why the list is empty and, when search or favorites hide every song, offers to lift both. */
export function EmptyLibrary({ filtered, onClearFilter }: { filtered: boolean; onClearFilter: () => void }) {
  const { t } = useI18n();
  if (!filtered) return <div className="empty">{t("empty")}</div>;
  return <div className="empty">
    <p role="status">{t("empty_filtered")}</p>
    <button type="button" className="sek" onClick={onClearFilter}>{t("filter_clear")}</button>
  </div>;
}

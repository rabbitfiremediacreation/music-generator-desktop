import { useI18n } from "../i18n";

/** Page switch of a song list. A list with a single page shows none. */
export function LibraryPages({ page, count, loaded, controls, onChange }: {
  page: number; count: number; loaded: boolean; controls: string; onChange: (page: number) => void;
}) {
  const { t, language } = useI18n();
  if (count <= 1 && page === 0) return null;
  return <nav className="library-pages" aria-label={t("lib_pages")}>
    <button type="button" className="sek mini" aria-controls={controls} disabled={page === 0} onClick={() => onChange(page - 1)}>{t("lib_prev")}</button>
    <span aria-live="polite" aria-atomic="true">{loaded && t("lib_page", (page + 1).toLocaleString(language), count.toLocaleString(language))}</span>
    <button type="button" className="sek mini" aria-controls={controls} disabled={page + 1 >= count} onClick={() => onChange(page + 1)}>{t("lib_next")}</button>
  </nav>;
}

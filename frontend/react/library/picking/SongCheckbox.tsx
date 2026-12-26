import { useI18n } from "../../i18n";
import type { SongPick } from "./useSongPicker";
import "./picking.css";

/** Checkbox of a library row. Songs that are still being created cannot be selected. */
export function SongCheckbox({ label, pick }: { label: string; pick: SongPick }) {
  const { t } = useI18n();
  return <label className="song-pick" title={pick.onPick ? undefined : t("library_delete_active")}>
    <input type="checkbox" aria-label={label} checked={pick.picked} disabled={!pick.onPick} onChange={pick.onPick} />
  </label>;
}

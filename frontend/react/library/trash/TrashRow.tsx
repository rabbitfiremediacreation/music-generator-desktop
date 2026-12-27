import { useState } from "react";
import { songLabel } from "../../../song-result";
import type { TrashedSong } from "../../../types";
import { useI18n } from "../../i18n";

/** One deleted song with its cover, the time of its deletion and what can be done with it. */
export function TrashRow({ song, busy, onRestore, onPurge }: {
  song: TrashedSong; busy: boolean; onRestore: () => void; onPurge: () => void;
}) {
  const { t, language } = useI18n(), [coverFailed, setCoverFailed] = useState(false);
  const label = songLabel(song);
  const deleted = new Date(song.deleted_at).toLocaleString(language, { dateStyle: "medium", timeStyle: "short" });
  return <li>
    <span className="trash-cover" aria-hidden="true">{song.cover_thumbnail_url && !coverFailed
      ? <img src={song.cover_thumbnail_url} alt="" width={40} height={40} loading="lazy" draggable={false} onError={() => setCoverFailed(true)} /> : "♪"}</span>
    <span className="trash-song"><b title={label}>{label}</b><small>{t("trash_deleted_at", deleted)}</small></span>
    <button type="button" className="sek mini" disabled={busy} aria-label={t("trash_restore_song", label)} onClick={onRestore}>{t("trash_restore")}</button>
    <button type="button" className="sek mini danger" disabled={busy} aria-label={t("trash_purge_song", label)} onClick={onPurge}>{t("trash_purge")}</button>
  </li>;
}

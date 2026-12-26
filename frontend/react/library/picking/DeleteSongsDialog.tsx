import { useEffect, useRef } from "react";
import { songLabel } from "../../../song-result";
import type { Song } from "../../../types";
import { useI18n } from "../../i18n";
import { Dialog } from "../../ui";

/** Ask once before deleting. The dialog names every song, so nothing unexpected can be confirmed. */
export function DeleteSongsDialog({ songs, busy, onClose, onConfirm }: {
  songs: Song[] | null; busy: boolean; onClose: () => void; onConfirm: (songs: Song[]) => void;
}) {
  const { t } = useI18n(), cancel = useRef<HTMLButtonElement>(null);
  const count = songs?.length ?? 0, open = songs !== null;
  useEffect(() => { if (open) cancel.current?.focus(); }, [open]);
  return <Dialog open={open} title={t("library_delete_q", count)} busy={busy} onClose={onClose} className="delete-songs">
    {songs && <>
      <h2 className="col-title">{t("library_delete_q", count)}</h2>
      <p>{t("library_delete_final")}</p>
      <ul tabIndex={0} aria-label={t("library_picked", count)}>{songs.map(song => <li key={song.id}>{songLabel(song)}</li>)}</ul>
      <p role="status" className="small">{busy && t("library_deleting")}</p>
      <div className="submit">
        <button ref={cancel} type="button" className="sek" disabled={busy} onClick={onClose}>{t("cancel")}</button>
        <button type="button" className="aktion danger" disabled={busy} onClick={() => onConfirm(songs)}>{t("library_delete_n", count)}</button>
      </div>
    </>}
  </Dialog>;
}

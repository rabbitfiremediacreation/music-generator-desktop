import { useEffect, useRef } from "react";
import { songLabel } from "../../../song-result";
import type { TrashedSong } from "../../../types";
import { useI18n } from "../../i18n";
import { Dialog } from "../../ui";

type NamedSong = Pick<TrashedSong, "id" | "title" | "caption">;

/** Ask once before deleting. The dialog names every song, so nothing unexpected can be confirmed. */
export function ConfirmSongsDialog<Item extends NamedSong>({ songs, busy, title, hint, action, progress, onClose, onConfirm }: {
  songs: Item[] | null; busy: boolean; title: string; hint: string; action: string; progress: string;
  onClose: () => void; onConfirm: (songs: Item[]) => void;
}) {
  const { t } = useI18n(), cancel = useRef<HTMLButtonElement>(null);
  const open = songs !== null;
  useEffect(() => { if (open) cancel.current?.focus(); }, [open]);
  return <Dialog open={open} title={title} busy={busy} onClose={onClose} className="delete-songs">
    {songs && <>
      <h2 className="col-title">{title}</h2>
      <p>{hint}</p>
      <ul tabIndex={0} aria-label={t("library_picked", songs.length)}>{songs.map(song => <li key={song.id}>{songLabel(song)}</li>)}</ul>
      <p role="status" className="small">{busy && progress}</p>
      <div className="submit">
        <button ref={cancel} type="button" className="sek" disabled={busy} onClick={onClose}>{t("cancel")}</button>
        <button type="button" className="aktion danger" disabled={busy} onClick={() => onConfirm(songs)}>{action}</button>
      </div>
    </>}
  </Dialog>;
}

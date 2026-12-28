import { useEffect, useRef, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { songLabel } from "../../../song-result";
import type { Song } from "../../../types";
import { invalidateLibrary } from "../../data";
import { useI18n } from "../../i18n";
import { usePlayer } from "../../player";
import { ConfirmSongsDialog } from "./ConfirmSongsDialog";
import { deleteFailureText, deleteSongs } from "./delete-songs";
import type { SongPicker } from "./useSongPicker";
import "./picking.css";

/** Controls of the selection mode, the confirmation and the outcome of the last deletion. */
export function PickingBar({ picker }: { picker: SongPicker }) {
  const { t } = useI18n(), client = useQueryClient(), player = usePlayer();
  const bar = useRef<HTMLDivElement>(null);
  const [confirming, setConfirming] = useState<Song[] | null>(null);
  const removal = useMutation({
    mutationFn: async (songs: Song[]) => {
      const failures = await deleteSongs(songs, player.clear);
      await invalidateLibrary(client);
      return { failures, deleted: songs.length - failures.length };
    },
    onSuccess: ({ failures }) => {
      picker.pick(failures.map(failure => failure.song.id));
      setConfirming(null);
    },
  });
  const { data: outcome } = removal, count = picker.songs.length;
  /** The delete button is disabled after a full success, so the focus moves to the bar. */
  useEffect(() => { if (outcome) bar.current?.focus(); }, [outcome]);
  function confirm() {
    removal.reset();
    setConfirming(picker.songs);
  }
  return <>
    <div ref={bar} className="picking-bar" role="group" aria-label={t("library_pick")} tabIndex={-1}>
      <span aria-live="polite">{t("library_picked", count)}</span>
      <button type="button" className="sek mini" disabled={picker.allPicked} onClick={picker.pickAll}>{t("library_pick_page")}</button>
      <button type="button" className="sek mini" disabled={!count} onClick={() => picker.pick([])}>{t("library_pick_none")}</button>
      <button type="button" className="sek mini danger" disabled={!count} onClick={confirm}>{t("library_delete_n", count)}</button>
      <button type="button" className="sek mini" onClick={picker.stop}>{t("library_pick_end")}</button>
    </div>
    <p role="status" className="picking-deleted">{outcome && outcome.deleted > 0 && t("library_deleted", outcome.deleted)}</p>
    {outcome && outcome.failures.length > 0 && <div role="alert" className="picking-failures">
      <p>{t("library_delete_failed", outcome.failures.length)}</p>
      <ul>{outcome.failures.map(({ song, error }) => <li key={song.id}><b>{songLabel(song)}</b>: {deleteFailureText(error, t)}</li>)}</ul>
    </div>}
    <ConfirmSongsDialog songs={confirming} busy={removal.isPending} title={t("library_delete_q", confirming?.length ?? 0)} hint={t("library_delete_hint")}
      action={t("library_delete_n", confirming?.length ?? 0)} progress={t("library_deleting")} onClose={() => setConfirming(null)} onConfirm={removal.mutate} />
  </>;
}

import { useRef, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { backend } from "../../../backend";
import type { TrashedSong } from "../../../types";
import { invalidateLibrary, trashQuery } from "../../data";
import { useI18n } from "../../i18n";
import { Dialog, ErrorState, LoadingState } from "../../ui";
import { ConfirmSongsDialog } from "../picking/ConfirmSongsDialog";
import { TrashRow } from "./TrashRow";

/** Restore deleted songs or, after a confirmation of its own, delete them permanently. */
export function TrashDialog({ onClose }: { onClose: () => void }) {
  const { t } = useI18n(), client = useQueryClient(), heading = useRef<HTMLHeadingElement>(null);
  const trash = useQuery(trashQuery()), songs = trash.data ?? [];
  const [purging, setPurging] = useState<TrashedSong[] | null>(null);
  /** The pressed button may be gone afterwards, so the focus moves to the heading. */
  const change = useMutation({
    mutationFn: (action: () => Promise<void>) => action(),
    onSettled: async () => {
      await invalidateLibrary(client);
      setPurging(null);
      heading.current?.focus();
    },
  });
  return <>
    <Dialog open title={t("trash_title")} busy={change.isPending} onClose={onClose} className="trash-dialog">
      <h2 ref={heading} className="col-title" tabIndex={-1}>{t("trash_title")}</h2>
      {change.error && <ErrorState error={change.error} />}
      {trash.error && <ErrorState error={trash.error} retry={() => void trash.refetch()} />}
      {trash.isPending && <LoadingState />}
      {trash.isSuccess && <p className="small">{t(songs.length ? "trash_hint" : "trash_empty")}</p>}
      {songs.length > 0 && <ul aria-label={t("trash_count", songs.length)}>
        {songs.map(song => <TrashRow key={song.id} song={song} busy={change.isPending}
          onRestore={() => change.mutate(() => backend.restore(song.id))} onPurge={() => setPurging([song])} />)}
      </ul>}
      <div className="submit">
        <button type="button" className="sek" disabled={change.isPending} onClick={onClose}>{t("desktop_close")}</button>
        {songs.length > 0 && <button type="button" className="sek danger" disabled={change.isPending} onClick={() => setPurging(songs)}>{t("trash_purge_all")}</button>}
      </div>
    </Dialog>
    <ConfirmSongsDialog songs={purging} busy={change.isPending} title={t("trash_purge_q", purging?.length ?? 0)} hint={t("trash_purge_final")}
      action={t("trash_purge")} progress={t("trash_purging")} onClose={() => setPurging(null)}
      onConfirm={chosen => change.mutate(() => backend.purge(chosen.map(song => song.id)))} />
  </>;
}

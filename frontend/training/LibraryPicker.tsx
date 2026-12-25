import { useState } from "react";
import { useI18n } from "../react/i18n";
import { LibrarySongs } from "../react/library/LibrarySongs";
import { Dialog } from "../react/ui";
import type { Song } from "../types";

const SHOWN = 20;

/** Choose finished songs of the library for a dataset. */
export function LibraryPicker({ onAdd, onClose }: { onAdd: (songs: Song[]) => void; onClose: () => void }) {
  const { t } = useI18n(), [songs, setSongs] = useState<Song[]>([]);
  return <Dialog open title={t("training_library")} onClose={onClose}>
    <div className="training-library">
      <LibrarySongs shown={SHOWN} chosen={songs.map(song => song.id)} onAdd={song => setSongs(chosen => [...chosen, song])}
        onDrop={id => setSongs(chosen => chosen.filter(song => song.id !== id))} />
      <div className="training-actions">
        <button type="button" className="sek" onClick={onClose}>{t("cancel")}</button>
        <button type="button" className="aktion" disabled={!songs.length} onClick={() => onAdd(songs)}>{t("training_library_add", songs.length)}</button>
      </div>
    </div>
  </Dialog>;
}

import { useQuery } from "@tanstack/react-query";
import { useDesktopFrame } from "../../react/desktop";
import { settingsQuery } from "../../react/data";
import { useI18n } from "../../react/i18n";
import { SongIcon } from "../../react/library/SongIcon";
import type { Song } from "../../types";
import { flashApi } from "../api";

/** Opens the sheet with lyrics and chords. For songs with a stored score. Shown with the Labs switch if the app can read the score and it has chords. */
export function ChordSheetButton({ song }: { song: Song }) {
  const { t } = useI18n(), frame = useDesktopFrame();
  const labs = useQuery(settingsQuery()).data?.labs_chord_sheet === true;
  const sheet = useQuery({
    queryKey: ["flash", "chord-sheet", song.id, song.file], queryFn: () => flashApi.chordSheet(song.id),
    enabled: labs, retry: false, staleTime: Infinity,
  }).data;
  if (!labs || !sheet?.sections.some(section => section.chords.length)) return null;
  return <button type="button" className="sek song-detail-toggle" aria-haspopup="dialog" onClick={() => frame.openChordSheet({ song, sheet })}>
    <SongIcon name="chords" />{t("chord_sheet")}
  </button>;
}

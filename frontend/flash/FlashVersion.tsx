import { useQuery } from "@tanstack/react-query";
import { backend } from "../backend";
import { queryKeys } from "../react/data";
import { useI18n } from "../react/i18n";
import { songLabel } from "../song-result";
import type { ReuseFocus, ReuseSong, Song } from "../types";
import { flashText } from "./messages";
import type { FlashOptions } from "./types";
import { flashVersion } from "./versions";

/** Both actions fill the form from the same score and differ in the field the user changes first. */
export function FlashScoreVersion({ song, focus, onReuse }: { song: Song; focus: ReuseFocus; onReuse: ReuseSong }) {
  const { language } = useI18n();
  const text = flashText(language);
  return <div className="flash-version-form">
    <p className="small">{focus === "lyrics" ? text.version_lyrics_hint : text.version_style_hint}</p>
    <button type="button" className="sek" onClick={() => onReuse(flashVersion(song, focus, language), focus)}>
      {focus === "lyrics" ? text.version_lyrics_action : text.version_style_action}
    </button>
  </div>;
}

/** The current state of an original. The query fails after it was deleted. */
export const useOrigin = (id = "") => useQuery({
  queryKey: queryKeys.song(id), queryFn: () => backend.song(id), enabled: id !== "", retry: false, networkMode: "always",
});

/** Name the original by its current title, also after it was renamed or deleted. */
function OriginName({ id }: { id: string }) {
  const text = flashText(useI18n().language);
  const origin = useOrigin(id);
  if (origin.isPending) return null;
  return origin.isSuccess ? text.version_of(songLabel(origin.data)) : text.version_of_deleted;
}

export function FlashOrigin({ options }: { options?: FlashOptions }) {
  const id = options?.retake?.song_id ?? options?.source_song_id;
  return id ? <p className="small"><OriginName id={id} /></p> : null;
}

/** Say next to the start button what a linked version will and will not keep. */
export function FlashVersionNote({ options }: { options: FlashOptions }) {
  const text = flashText(useI18n().language);
  if (!options.source_song_id || !options.score?.trim()) return null;
  return <p className="flash-version-note" role="status"><strong><OriginName id={options.source_song_id} />.</strong> {text.version_hint}</p>;
}

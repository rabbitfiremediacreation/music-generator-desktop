import { useQuery } from "@tanstack/react-query";
import { backend } from "../backend";
import { PopupMenuItem } from "../PopupMenu";
import { queryKeys } from "../react/data";
import { useI18n } from "../react/i18n";
import { songLabel } from "../song-result";
import type { ReuseSong, Song } from "../types";
import { flashText } from "./messages";
import type { FlashOptions } from "./types";
import { flashVersion, flashVersionKinds } from "./versions";

/** Both actions fill the form from the same score and differ in the field the user changes first. */
export function FlashVersionItems({ song, close, onReuse }: { song: Song; close: () => void; onReuse: ReuseSong }) {
  const { language } = useI18n();
  const text = flashText(language);
  return flashVersionKinds(song).map(focus => <PopupMenuItem key={focus} close={close}
    onChoose={() => onReuse(flashVersion(song, focus, language), focus)}>{focus === "lyrics" ? text.version_lyrics : text.version_remix}</PopupMenuItem>);
}

/** Name the original by its current title, also after it was renamed or deleted. */
function OriginName({ id }: { id: string }) {
  const text = flashText(useI18n().language);
  const origin = useQuery({ queryKey: queryKeys.song(id), queryFn: () => backend.song(id), retry: false, networkMode: "always" });
  if (origin.isPending) return null;
  return origin.isSuccess ? text.version_of(songLabel(origin.data)) : text.version_of_deleted;
}

export function FlashOrigin({ options }: { options?: FlashOptions }) {
  return options?.source_song_id ? <p className="small"><OriginName id={options.source_song_id} /></p> : null;
}

/** Say next to the start button what a linked version will and will not keep. */
export function FlashVersionNote({ options }: { options: FlashOptions }) {
  const text = flashText(useI18n().language);
  if (!options.source_song_id || !options.score?.trim()) return null;
  return <p className="flash-version-note" role="status"><strong><OriginName id={options.source_song_id} />.</strong> {text.version_hint}</p>;
}

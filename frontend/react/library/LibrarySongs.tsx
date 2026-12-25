import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { songLabel } from "../../song-result";
import type { Song } from "../../types";
import { songPageQuery } from "../data";
import { useI18n } from "../i18n";
import { ErrorState } from "../ui";
import "./library-songs.css";

interface Props { first?: Song; shown: number; chosen: string[]; onAdd: (song: Song) => void; onDrop: (id: string) => void }

/** Search the library for songs with a recording. Without a search the song in `first` comes first. */
export function LibrarySongs({ first, shown, chosen, onAdd, onDrop }: Props) {
  const { t } = useI18n(), [search, setSearch] = useState("");
  const page = useQuery(songPageQuery({ q: search, recorded: true }, 0, shown));
  const found = page.data?.songs ?? [];
  const songs = search || !first ? found : [first, ...found.filter(song => song.id !== first.id)];
  return <>
    <input type="search" aria-label={t("library_songs_search")} placeholder={t("library_songs_search")} value={search} onChange={event => setSearch(event.currentTarget.value)} />
    {page.error && <ErrorState error={page.error} retry={() => void page.refetch()} />}
    <div className="library-songs">
      {songs.map(song => <label key={song.id}>
        <input type="checkbox" checked={chosen.includes(song.id)} onChange={event => event.currentTarget.checked ? onAdd(song) : onDrop(song.id)} />
        {songLabel(song)}
      </label>)}
    </div>
  </>;
}

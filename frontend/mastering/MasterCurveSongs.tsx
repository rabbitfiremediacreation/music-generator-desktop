import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { songPageQuery } from "../react/data";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { songLabel } from "../song-result";
import type { Song } from "../types";

const SHOWN = 8;

interface Props { first: Song; chosen: string[]; onAdd: (song: Song) => void; onDrop: (id: string) => void }

/** Search the library for songs with a recording. Without a search the song of the dialog comes first. */
export function MasterCurveSongs({ first, chosen, onAdd, onDrop }: Props) {
  const { t } = useI18n(), [search, setSearch] = useState("");
  const page = useQuery(songPageQuery({ q: search, recorded: true }, 0, SHOWN));
  const found = page.data?.songs ?? [];
  const songs = search ? found : [first, ...found.filter(song => song.id !== first.id)];
  return <>
    <input type="search" aria-label={t("master_curve_search")} placeholder={t("master_curve_search")} value={search} onChange={event => setSearch(event.currentTarget.value)} />
    {page.error && <ErrorState error={page.error} retry={() => void page.refetch()} />}
    <div className="master-curve-songs">
      {songs.map(song => <label key={song.id}>
        <input type="checkbox" checked={chosen.includes(song.id)} onChange={event => event.currentTarget.checked ? onAdd(song) : onDrop(song.id)} />
        {songLabel(song)}
      </label>)}
    </div>
  </>;
}

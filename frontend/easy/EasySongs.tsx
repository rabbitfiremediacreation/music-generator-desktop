import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { orderedAudioFormats } from "../audio-formats";
import { queueQuery, settingsQuery, songPageQuery } from "../react/data";
import { useI18n } from "../react/i18n";
import { LibraryPages } from "../react/library/LibraryPages";
import { TrashButton } from "../react/library/trash/TrashButton";
import { ErrorState, LoadingState } from "../react/ui";
import { EasySongRow } from "./EasySongRow";

const PAGE_SIZE = 20;

/** All songs, newest first, without folders, search or filters. */
export function EasySongs() {
  const { t } = useI18n();
  const [page, setPage] = useState(0);
  const songs = useQuery(songPageQuery({ q: "", favorites: false, folder: "" }, page * PAGE_SIZE, PAGE_SIZE));
  const settings = useQuery(settingsQuery()).data, queue = useQuery(queueQuery()).data;
  const formats = orderedAudioFormats(settings?.export_format, settings?.export_formats, settings?.mp3_available);
  const pages = Math.max(1, Math.ceil((songs.data?.total ?? 0) / PAGE_SIZE));
  if (songs.data && !songs.isPlaceholderData && page >= pages) setPage(pages - 1);
  return <section className="card easy-songs" aria-labelledby="easy-songs-heading">
    <header className="easy-songs-head"><h2 id="easy-songs-heading" className="col-title" tabIndex={-1}>{t("easy_songs")}</h2><TrashButton /></header>
    {songs.error && <ErrorState error={songs.error} retry={() => void songs.refetch()} />}
    {songs.isPending && <LoadingState />}
    {songs.data?.total === 0 && <p className="small">{t("easy_no_songs")}</p>}
    <div id="easy-song-list" className="easy-song-list"><div className="easy-song-grid">
      {songs.data?.songs.map(song => <EasySongRow key={song.id} song={song} formats={formats} queueProgress={queue?.progress} />)}
    </div></div>
    <LibraryPages page={page} count={pages} loaded={songs.isSuccess} controls="easy-song-list" onChange={setPage} />
  </section>;
}

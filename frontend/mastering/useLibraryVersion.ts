import { useQuery } from "@tanstack/react-query";
import { useEffect, useEffectEvent } from "react";
import { backend } from "../backend";
import { queryKeys } from "../react/data";
import { usePlayer } from "../react/player";
import type { Song } from "../types";
import { playsMaster } from "./playback";

/** Changes whenever playing the song again would sound different. */
const version = (song: Song) => JSON.stringify([song.file, playsMaster(song), song.master?.result ? song.master.finished_at : null]);

/** Let the loaded song always play the version that the library uses and exports. */
export function useLibraryVersion() {
  const { heard, hear, setError } = usePlayer(), id = heard?.id ?? "";
  const { data: latest, isFetching } = useQuery({ queryKey: queryKeys.song(id), queryFn: () => backend.song(id), enabled: id !== "" });
  const follow = useEffectEvent((next: Song) => {
    if (heard && next.status === "done" && version(next) !== version(heard)) hear(next).catch(error => setError(String(error)));
  });
  useEffect(() => { if (latest && !isFetching) follow(latest); }, [latest, isFetching]);
}

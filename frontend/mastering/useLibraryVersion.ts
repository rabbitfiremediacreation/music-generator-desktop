import { useIsMutating, useQuery } from "@tanstack/react-query";
import { useEffect, useEffectEvent } from "react";
import { backend } from "../backend";
import { queryKeys } from "../react/data";
import { usePlayer } from "../react/player";
import type { Song } from "../types";
import { heardKey } from "./playback";
import { versionChoice } from "./useVersionChoice";

/** Let the loaded song always play the version that the library uses and exports. A choice in progress is already audible. */
export function useLibraryVersion() {
  const { heard, hear, setError } = usePlayer(), id = heard?.id ?? "";
  const { data: latest, isFetching } = useQuery({ queryKey: queryKeys.song(id), queryFn: () => backend.song(id), enabled: id !== "" });
  const choosing = useIsMutating({ mutationKey: versionChoice }) > 0;
  const follow = useEffectEvent((next: Song) => {
    if (heard && next.status === "done" && heardKey(next) !== heardKey(heard)) hear(next).catch(error => setError(String(error)));
  });
  useEffect(() => { if (latest && !isFetching && !choosing) follow(latest); }, [latest, isFetching, choosing]);
}

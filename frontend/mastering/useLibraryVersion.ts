import { useIsMutating, useQuery } from "@tanstack/react-query";
import { useEffect, useEffectEvent } from "react";
import { backend } from "../backend";
import { queryKeys } from "../react/data";
import { usePlayer } from "../react/player";
import type { Song } from "../types";
import { versionChoice } from "./useVersionChoice";

/**
 * Let the loaded song always play the version that the library uses and exports. A choice in progress comes first,
 * unless its master is gone. A version that cannot be played loads again, so the player stops and shows why.
 */
export function useLibraryVersion() {
  const { heard, hear, reload } = usePlayer(), id = heard?.id ?? "";
  const { data: latest, isFetching } = useQuery({ queryKey: queryKeys.song(id), queryFn: () => backend.song(id), enabled: id !== "" });
  const choosing = useIsMutating({ mutationKey: versionChoice }) > 0;
  const follow = useEffectEvent((next: Song) => { if (next.status === "done") hear(next).catch(() => reload(next)); });
  useEffect(() => {
    if (latest && !isFetching && !(choosing && latest.master?.result)) follow(latest);
  }, [latest, isFetching, choosing]);
}

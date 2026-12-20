import { useIsMutating, useQuery } from "@tanstack/react-query";
import { useEffect, useEffectEvent } from "react";
import { backend } from "../backend";
import { queryKeys } from "../react/data";
import { usePlayer } from "../react/player";
import { sameRecordings } from "./playback";
import { versionChoice } from "./useVersionChoice";

/**
 * Let the loaded song always play the version that the library uses and exports. It follows every answer of the library,
 * so it also returns after a choice that failed. Only a choice in progress between the same recordings comes first.
 * A version that cannot be played loads again, so the player stops and shows why.
 */
export function useLibraryVersion() {
  const { heard, hear, reload, wish, playback } = usePlayer(), id = heard?.id ?? "";
  const { data: latest, dataUpdatedAt, isFetching } = useQuery({ queryKey: queryKeys.song(id), queryFn: () => backend.song(id), enabled: id !== "" });
  const choosing = useIsMutating({ mutationKey: versionChoice }) > 0;
  const follow = useEffectEvent(async () => {
    if (isFetching || latest?.status !== "done") return;
    if (choosing && wish.current && sameRecordings(latest, wish.current.song)) return;
    if (await hear(latest) === "failed" && playback.current === "ready") void reload(latest);
  });
  useEffect(() => { void follow(); }, [latest, dataUpdatedAt, isFetching, choosing]);
}

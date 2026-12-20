import { keepPreviousData, skipToken, useQuery } from "@tanstack/react-query";
import type { Song } from "../types";
import { flashApi } from "./api";

/**
 * Ask how a song can still be continued. Nothing counts as allowed before the backend confirms it,
 * so an answer from an earlier view is forgotten and a failed refresh withdraws the last one.
 * Below "models", so removing intermediate results asks again.
 */
export function useFlashContinuation(song?: Song) {
  const query = useQuery({
    queryKey: ["models", "flash-continuation", song?.id, song?.file],
    queryFn: song ? () => flashApi.continuation(song.id) : skipToken,
    staleTime: 0, gcTime: 0, placeholderData: song && keepPreviousData,
  });
  return { waiting: Boolean(song) && query.isPending, allowed: query.isSuccess ? query.data : undefined, error: query.error };
}

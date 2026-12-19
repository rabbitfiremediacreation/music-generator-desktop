import { useQuery } from "@tanstack/react-query";
import type { Song } from "../types";
import { flashApi } from "./api";
import { flashResult, isFlashSong } from "./profile";
import type { FlashSection } from "./types";

const none: FlashSection[] = [];

/** Calculated sections of the active version of a finished song. Songs without a readable score have none. */
export function useFlashSections(song: Song): FlashSection[] {
  const enabled = song.status === "done" && isFlashSong(song) && Boolean(flashResult(song)?.score);
  return useQuery({
    queryKey: ["flash", "sections", song.id, song.file], queryFn: () => flashApi.sections(song.id), enabled, retry: false, staleTime: Infinity,
  }).data ?? none;
}

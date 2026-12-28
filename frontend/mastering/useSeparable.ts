import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { backend } from "../backend";
import { useStemCatalog } from "../react/stems/data";
import type { Song } from "../types";

const SEPARATION_MODEL = "htdemucs";

/**
 * Whether a song can be mastered with separated tracks: always with the separation model, without it only while the song
 * has complete tracks of its own.
 */
export function useSeparable(song: Song) {
  const models = useStemCatalog();
  const installed = models.data?.models.some(model => model.id === SEPARATION_MODEL && model.status === "ready") ?? false;
  const tracks = useQuery({
    queryKey: ["master-tracks", song.id, song.file, song.master?.id, song.master?.finished_at, song.stem_status, song.stem_project_count],
    queryFn: () => backend.hasMasterTracks(song.id), enabled: !models.isPending && !installed,
    staleTime: 0, retry: false, placeholderData: keepPreviousData,
  });
  return { separable: installed || tracks.data === true, pending: models.isPending || tracks.isLoading };
}

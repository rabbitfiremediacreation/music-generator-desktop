import { useQueries } from "@tanstack/react-query";
import { drumApi } from "../../../drums";
import type { Track } from "../../../stems";

/** Roles of the mix's played layers that were rendered by the drum sampler and can be edited again. */
export function useDrumSessions(id: string | undefined, tracks: readonly Track[]) {
  const roles = [...new Set(tracks.map(track => track.replacement ?? track.role).filter(role => role.startsWith("layer_")))];
  return useQueries({
    queries: roles.map(role => ({
      queryKey: ["stem-drum-session", id, role], queryFn: () => drumApi.session(id ?? "", role),
      enabled: Boolean(id), networkMode: "always" as const, retry: false, staleTime: Infinity,
    })),
    combine: results => new Set(roles.filter((_, index) => results[index].data)),
  });
}

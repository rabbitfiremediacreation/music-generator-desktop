import { useMutation, useQueryClient } from "@tanstack/react-query";
import { backend } from "../backend";
import { invalidateLibrary } from "../react/data";
import { usePlayer } from "../react/player";
import type { Song } from "../types";

export const versionChoice = ["master-version"];

/** Choose between original and master. The player exchanges them at once, the library stores the choices one after another. */
export function useVersionChoice(song: Song) {
  const client = useQueryClient(), { hear, setError } = usePlayer();
  const select = useMutation({
    mutationKey: versionChoice, scope: { id: versionChoice[0] },
    mutationFn: (master: boolean) => backend.selectMaster(song.id, master),
    onSettled: () => invalidateLibrary(client),
  });
  return {
    chosen: select.isPending ? select.variables : undefined, error: select.error,
    choose: (master: boolean) => {
      hear({ ...song, master_active: master }).catch(error => setError(String(error)));
      select.mutate(master);
    },
  };
}

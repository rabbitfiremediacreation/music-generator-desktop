import { useMutation, useQueryClient } from "@tanstack/react-query";
import { backend } from "../backend";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { usePlayer } from "../react/player";
import type { Song } from "../types";

export const versionChoice = ["master-version"];

/**
 * Choose between original and master. The player exchanges them at once, the library stores the choices one after another.
 * It keeps its version if the chosen one cannot be played, and the player returns to that.
 */
export function useVersionChoice(song: Song) {
  const client = useQueryClient(), { hear } = usePlayer(), { t } = useI18n();
  const select = useMutation({
    mutationKey: versionChoice, scope: { id: versionChoice[0] },
    mutationFn: async ({ master, playable }: { master: boolean; playable: Promise<boolean> }) => {
      if (!await playable) throw new Error(t("master_unplayable"));
      await backend.selectMaster(song.id, master);
    },
    onSettled: () => invalidateLibrary(client),
  });
  return {
    chosen: select.isPending ? select.variables.master : undefined, error: select.error,
    choose: (master: boolean) => select.mutate({ master, playable: hear({ ...song, master_active: master }).then(() => true, () => false) }),
  };
}

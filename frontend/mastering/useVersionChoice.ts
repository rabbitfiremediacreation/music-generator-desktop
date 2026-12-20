import { useMutation, useQueryClient } from "@tanstack/react-query";
import { backend } from "../backend";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { usePlayer, type Outcome } from "../react/player";
import type { Song } from "../types";

export const versionChoice = ["master-version"];

/**
 * Choose between original and master. The player exchanges them at once, the library stores the choices one after another,
 * but only what was heard. Afterwards the player follows the library again.
 */
export function useVersionChoice(song: Song) {
  const client = useQueryClient(), { hear } = usePlayer(), { t } = useI18n();
  const select = useMutation({
    mutationKey: versionChoice, scope: { id: versionChoice[0] },
    mutationFn: async ({ master, hearing }: { master: boolean; hearing: Promise<Outcome> }) => {
      const outcome = await hearing;
      if (outcome === "failed") throw new Error(t("master_unplayable"));
      if (outcome === "heard") await backend.selectMaster(song.id, master);
    },
    onSettled: () => invalidateLibrary(client),
  });
  return {
    chosen: select.isPending ? select.variables.master : undefined, error: select.error,
    choose: (master: boolean) => select.mutate({ master, hearing: hear({ ...song, master_active: master }) }),
  };
}

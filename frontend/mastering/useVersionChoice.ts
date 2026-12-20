import { useMutation, useQueryClient } from "@tanstack/react-query";
import { backend } from "../backend";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { usePlayer, type Outcome } from "../react/player";
import type { Song } from "../types";
import { sameRecordings } from "./playback";

export const versionChoice = ["master-version"];

/**
 * Choose between original and master. The player exchanges them at once, the library stores the choices one after another,
 * but only what was heard. Afterwards the player follows the library again.
 * A choice and its error concern only the recordings it was made for, not a master that replaced them.
 */
export function useVersionChoice(song: Song) {
  const client = useQueryClient(), { hear, wish } = usePlayer(), { t } = useI18n();
  const select = useMutation({
    mutationKey: versionChoice, scope: { id: versionChoice[0] },
    mutationFn: async ({ choice, master, hearing }: { choice: Song; master: boolean; hearing: Promise<Outcome> }) => {
      const outcome = await hearing;
      if (outcome === "failed") throw new Error(t("master_unplayable"));
      const latest = wish.current?.song, replaced = latest?.id === choice.id && !sameRecordings(latest, choice);
      if (outcome === "heard" && !replaced) await backend.selectMaster(choice.id, master);
    },
    onSettled: () => invalidateLibrary(client),
  });
  return {
    chosen: select.isPending ? select.variables.master : undefined,
    error: select.variables && sameRecordings(select.variables.choice, song) ? select.error : null,
    choose: (master: boolean) => select.mutate({ choice: song, master, hearing: hear({ ...song, master_active: master }) }),
  };
}

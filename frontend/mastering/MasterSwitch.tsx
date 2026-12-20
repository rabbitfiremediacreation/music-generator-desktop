import { useMutation, useQueryClient } from "@tanstack/react-query";
import { backend } from "../backend";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { usePlayer } from "../react/player";
import { ErrorState } from "../react/ui";
import type { Song } from "../types";
import { MasterChoice } from "./MasterChoice";
import { playsMaster } from "./playback";

/** Compare original and master. A loaded song shows and changes the version that is heard right now. */
export function MasterSwitch({ song }: { song: Song }) {
  const { t } = useI18n(), client = useQueryClient(), { heard, hear } = usePlayer();
  const select = useMutation({
    mutationFn: async (master: boolean) => hear(await backend.selectMaster(song.id, master)),
    onSettled: () => invalidateLibrary(client),
  });
  if (!song.master?.result) return null;
  const current = heard?.id === song.id && heard.file === song.file ? heard : song;
  const master = select.isPending ? select.variables : playsMaster(current);
  return <>
    <MasterChoice layout="compact" legend={t("master_version")} value={master ? "master" : "original"}
      options={[{ value: "original", label: t("master_original") }, { value: "master", label: t("master_master") }]}
      onChange={version => { if (!select.isPending) select.mutate(version === "master"); }} />
    {select.error && <ErrorState error={select.error} />}
  </>;
}

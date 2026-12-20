import { useMutation, useQueryClient } from "@tanstack/react-query";
import { backend } from "../backend";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import type { Song } from "../types";
import { MasterChoice } from "./MasterChoice";
import { playsMaster } from "./playback";

/** Compare original and master. The player follows the choice. */
export function MasterSwitch({ song }: { song: Song }) {
  const { t } = useI18n(), client = useQueryClient();
  const select = useMutation({
    mutationFn: (master: boolean) => backend.selectMaster(song.id, master),
    onSettled: () => invalidateLibrary(client),
  });
  if (!song.master?.result) return null;
  const master = select.isPending ? select.variables : playsMaster(song);
  return <>
    <MasterChoice layout="compact" legend={t("master_version")} value={master ? "master" : "original"}
      options={[{ value: "original", label: t("master_original") }, { value: "master", label: t("master_master") }]}
      onChange={version => { if (!select.isPending) select.mutate(version === "master"); }} />
    {select.error && <ErrorState error={select.error} />}
  </>;
}

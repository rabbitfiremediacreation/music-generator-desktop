import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import type { Song } from "../types";
import { MasterChoice } from "./MasterChoice";
import { playsMaster } from "./playback";
import { useVersionChoice } from "./useVersionChoice";

/** Compare original and master. The player follows the choice. */
export function MasterSwitch({ song }: { song: Song }) {
  const { t } = useI18n(), { chosen, choose, error } = useVersionChoice(song);
  if (!song.master?.result) return null;
  return <>
    <MasterChoice layout="compact" legend={t("master_version")} value={chosen ?? playsMaster(song) ? "master" : "original"}
      options={[{ value: "original", label: t("master_original") }, { value: "master", label: t("master_master") }]}
      onChange={version => choose(version === "master")} />
    {error && <ErrorState error={error} />}
  </>;
}

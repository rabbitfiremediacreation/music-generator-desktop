import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useEffect, useEffectEvent, useRef } from "react";
import { backend } from "../backend";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { usePlayer } from "../react/player";
import { ErrorState } from "../react/ui";
import type { Song } from "../types";
import { MasterSwitch } from "./MasterSwitch";

/** Let a loaded song continue with the master that has just been finished. */
function useNewMaster(song: Song) {
  const { hear } = usePlayer(), finished = song.master?.finished_at, known = useRef(finished);
  const exchange = useEffectEvent(() => { void hear(song); });
  useEffect(() => {
    if (finished && finished !== known.current) exchange();
    known.current = finished;
  }, [finished]);
}

/** Listen to the finished master, compare it with the original or remove it. */
export function MasterResult({ song, disabled }: { song: Song; disabled: boolean }) {
  const { t, language } = useI18n(), client = useQueryClient(), player = usePlayer();
  const master = song.master, result = master?.result;
  useNewMaster(song);
  const remove = useMutation({
    mutationFn: async () => { if (master) await player.hear(await backend.removeMaster(song.id, master.id)); },
    onSettled: () => invalidateLibrary(client),
  });
  if (!result) return null;
  const level = (value: number) => value.toLocaleString(language, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const { loudness_before: before, loudness_after: after } = result;
  const playing = player.playing && player.song?.id === song.id;
  return <div className="master-result">
    <div className="master-result-listen">
      <button type="button" className="aktion round" aria-label={t(playing ? "pause" : "play")} onClick={() => player.play(song)}>{playing ? "❚❚" : "▶"}</button>
      <MasterSwitch song={song} />
      <button type="button" className="sek" disabled={disabled || remove.isPending} onClick={() => remove.mutate()}>{t("master_remove")}</button>
    </div>
    <p className="small">
      {t(`master_${result.options.preset}`)} · {t(`master_way_${result.way}`)}
      {before != null && after != null && ` · ${level(before)} → ${level(after)} LUFS`}
      <br />{t("master_level_hint")}
    </p>
    {remove.error && <ErrorState error={remove.error} />}
  </div>;
}

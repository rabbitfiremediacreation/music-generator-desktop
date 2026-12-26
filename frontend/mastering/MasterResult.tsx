import { useMutation, useQueryClient } from "@tanstack/react-query";
import { backend } from "../backend";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { usePlayer } from "../react/player";
import { ErrorState } from "../react/ui";
import type { Song } from "../types";
import { MasterSwitch } from "./MasterSwitch";

/** Listen to the finished master, compare it with the original or remove it. */
export function MasterResult({ song, disabled }: { song: Song; disabled: boolean }) {
  const { t, language } = useI18n(), client = useQueryClient(), player = usePlayer();
  const master = song.master, result = master?.result;
  const remove = useMutation({
    mutationFn: async () => { if (master) await backend.removeMaster(song.id, master.id); },
    onSettled: () => invalidateLibrary(client),
  });
  if (!result) return null;
  const level = (value: number) => value.toLocaleString(language, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const { loudness_before: before, loudness_after: after, true_peak: peak, limiting, deepest } = result;
  const tiktok = result.options.tiktok ?? "off";
  const missed = result.reach === "capped" || result.reach === "missed" ? `master_${result.reach}` : null;
  const warnings = [missed, result.audible ? "master_audible" : null].filter(warning => warning != null);
  const playing = player.playing && player.song?.id === song.id;
  return <div className="master-result">
    <div className="master-result-listen">
      <button type="button" className="aktion round" aria-label={t(playing ? "pause" : "play")} onClick={() => player.play(song)}>{playing ? "❚❚" : "▶"}</button>
      <MasterSwitch song={song} />
      <button type="button" className="sek" disabled={disabled || remove.isPending} onClick={() => remove.mutate()}>{t("master_remove")}</button>
    </div>
    <p className="small">
      {t(`master_${result.options.preset}`)} · {t(`master_way_${result.way}`)}
      {result.options.maximizer !== "off" && ` · ${t("master_maximizer")}: ${t(`master_${result.options.maximizer}`)}`}
      {result.options.loudness !== "preset" && ` · ${t("master_loudness")}: ${t(`master_loudness_${result.options.loudness}`)}`}
      {tiktok !== "off" && ` · ${t("master_tiktok")}: ${t(`master_tiktok_${tiktok}`)}`}
      {result.effect && ` · ${t("master_effect")}: ${result.effect}`}
      {before != null && after != null && ` · ${level(before)} → ${level(after)} LUFS`}
      {peak != null && ` · ${level(peak)} dBTP`}
      {limiting != null && ` · ${t("master_limiting")} ≈ ${level(limiting)} dB`}
      {deepest != null && `, ${t("master_deepest")} ≈ ${level(deepest)} dB`}
      <br />{t("master_level_hint")}
    </p>
    {warnings.map(warning => <p key={warning} className="small">⚠ {t(warning)}</p>)}
    {remove.error && <ErrorState error={remove.error} />}
  </div>;
}

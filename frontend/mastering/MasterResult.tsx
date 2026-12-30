import { useI18n } from "../react/i18n";
import { InlineSongPlayer } from "../react/player";
import type { Song } from "../types";
import type { Deck } from "./deck";
import { fadeSeconds } from "./limits";
import { MasterInfo } from "./MasterInfo";

/** Keep the same player available before the first render and after each new one. */
export function MasterResult({ song, onDeck }: { song: Song; onDeck: (deck: Deck | null) => void }) {
  return <div className="master-result">
    <InlineSongPlayer song={song} onDeck={onDeck} />
    <SavedResult song={song} />
  </div>;
}

function SavedResult({ song }: { song: Song }) {
  const { t, language } = useI18n();
  const master = song.master, result = master?.result;
  if (!result) return null;
  const level = (value: number) => value.toLocaleString(language, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const { loudness_before: before, loudness_after: after, true_peak: peak, limiting, deepest } = result;
  const tiktok = result.options.tiktok ?? "off";
  const missed = result.reach === "capped" || result.reach === "missed" ? `master_${result.reach}` : null;
  const warnings = [result.fallback, missed, result.audible ? "master_audible" : null].filter(warning => warning != null);
  return <>
    <p className="small">
      <strong>{t("master_last")}</strong> · {t(`master_${result.options.preset}`)} · {t(`master_way_${result.way}`)}
      {result.options.maximizer !== "off" && ` · ${t("master_maximizer")}: ${t(`master_${result.options.maximizer}`)}`}
      {result.options.loudness !== "preset" && ` · ${t("master_loudness")}: ${t(`master_loudness_${result.options.loudness}`)}`}
      {tiktok !== "off" && ` · ${t("master_tiktok")}: ${t(`master_tiktok_${tiktok}`)}`}
      {!!result.options.fade_out && ` · ${t("master_fade_out")}: ${fadeSeconds(result.options.fade_out, language)}`}
      {result.effect && ` · ${t("master_effect")}: ${result.effect}`}
      {before != null && after != null && ` · ${level(before)} → ${level(after)} LUFS`}
      {peak != null && ` · ${level(peak)} dBTP`}
      {limiting != null && ` · ${t("master_limiting")} ≈ ${level(limiting)} dB`}
      {deepest != null && `, ${t("master_deepest")} ≈ ${level(deepest)} dB`}
      {" "}<MasterInfo id="master-result-hint" label={t("master_version")} text={t("master_level_hint")} />
    </p>
    {warnings.map(warning => <p key={warning} className="small">⚠ {t(warning)}</p>)}
  </>;
}

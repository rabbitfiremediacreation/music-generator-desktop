import { useEffect, useEffectEvent, useState, type CSSProperties, type RefObject } from "react";
import { useI18n } from "../react/i18n";
import { usePlayer } from "../react/player";
import type { Song } from "../types";
import { measureOutput, type OutputLevel, type PreviewOutput } from "./output-level";
import { playsMaster } from "./playback";

const db = (peak: number) => 20 * Math.log10(peak);
const ticks = [0, -12, -24, -36, -48, -60];

export function MasterOutputMeter({ song, preview }: { song: Song; preview: RefObject<PreviewOutput> }) {
  const { t, language } = useI18n(), player = usePlayer();
  const [level, setLevel] = useState<OutputLevel | null>(null);
  const tick = useEffectEvent(() => {
    const sample = preview.current?.() ?? (player.song?.id === song.id ? player.deck.current?.meterSample() : null);
    setLevel(sample && "buffer" in sample ? measureOutput(sample) : sample ?? null);
  });
  useEffect(() => {
    const timer = setInterval(tick, 80);
    return () => clearInterval(timer);
  }, []);
  const selected = player.heard?.id === song.id ? player.heard : song;
  const result = song.master?.result;
  const integrated = level ? level.integrated : playsMaster(selected) ? result?.loudness_after : result?.loudness_before;
  const normal = (value: number) => Number.isFinite(value)
    ? value.toLocaleString(language, { minimumFractionDigits: 1, maximumFractionDigits: 1 })
    : "−∞";
  const columns = [
    { label: "L", unit: "dBFS", value: db(level?.left ?? 0) },
    { label: "R", unit: "dBFS", value: db(level?.right ?? 0) },
    { label: "M", unit: "LUFS", value: level?.loudness ?? -Infinity },
  ];
  return <fieldset className="master-output-meter">
    <legend className="lbl">{t("stem_master")}</legend>
    <div className="master-output-bars">
      <div className="master-output-scale" aria-hidden="true">{ticks.map(mark => <span key={mark}>{mark}</span>)}</div>
      {columns.map(({ label, unit, value }) => {
        const shown = Math.max(-60, Math.min(0, value));
        return <div className="master-output-column" key={label}>
          <div className="master-output-leds" role="meter" aria-valuemin={-60} aria-valuemax={0} aria-valuenow={shown}
            style={{ "--led-level": `${(shown + 60) / 60 * 100}%` } as CSSProperties}
            aria-label={`${t("stem_master")} · ${label} ${unit}`} aria-valuetext={`${normal(value)} ${unit}`} />
          <span aria-hidden="true">{label}</span>
        </div>;
      })}
    </div>
    <dl className="master-output-values">
      <div><dt>LUFS-M</dt><dd>{level ? normal(level.loudness) : "—"}</dd></div>
      <div><dt>LUFS-I</dt><dd>{integrated == null ? "—" : normal(integrated)}</dd></div>
    </dl>
  </fieldset>;
}

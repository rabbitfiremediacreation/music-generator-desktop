import { useState } from "react";
import { useI18n } from "../react/i18n";
import { MASTER_TRACKS, type MasterMix } from "./types";

/** Small level changes of the separated tracks, tucked away until they are needed. */
export function MasterMixer({ value, instrumental, disabled, onChange }: {
  value: MasterMix; instrumental: boolean; disabled: boolean; onChange: (mix: MasterMix) => void;
}) {
  const { t, language } = useI18n();
  const tracks = MASTER_TRACKS.filter(track => track !== "vocals" || !instrumental);
  const [open, setOpen] = useState(tracks.some(track => value[track] !== 0));
  const level = (decibels: number) => `${decibels.toLocaleString(language, { minimumFractionDigits: 1, signDisplay: "exceptZero" })} dB`;
  return <details className="master-mix" open={open} onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>{t("master_mix")}</summary>
    <p className="small">{t("master_mix_hint")}</p>
    <div className="master-mix-tracks">
      {tracks.map(track => <label key={track}>
        <span>{t(`stem_role_${track}`)}</span>
        <input type="range" min={-3} max={3} step={0.5} value={value[track]} disabled={disabled} aria-valuetext={level(value[track])}
          onChange={event => onChange({ ...value, [track]: event.currentTarget.valueAsNumber })} />
        <output>{level(value[track])}</output>
      </label>)}
    </div>
  </details>;
}

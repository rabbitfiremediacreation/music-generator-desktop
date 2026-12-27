import { useI18n } from "../react/i18n";

export function MasterFader({ label, value, disabled, onChange }: {
  label: string; value: number; disabled: boolean; onChange: (value: number) => void;
}) {
  const { t, language } = useI18n();
  const level = `${value.toLocaleString(language, { minimumFractionDigits: 1, signDisplay: "exceptZero" })} dB`;
  return <label className="master-fader">
    <span className="master-fader-scale" aria-hidden="true"><span>+3</span><span>0</span><span>−3</span></span>
    <input type="range" min={-3} max={3} step={0.5} value={value} disabled={disabled}
      aria-label={`${label} · ${t("master_mix")}`} aria-orientation="vertical" aria-valuetext={level}
      onChange={event => onChange(event.currentTarget.valueAsNumber)} />
    <output>{level}</output>
  </label>;
}

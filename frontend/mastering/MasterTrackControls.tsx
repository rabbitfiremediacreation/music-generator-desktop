import { useI18n } from "../react/i18n";
import { COMPRESSOR_LIMITS, FREQUENCY_LIMITS, GAIN_LIMITS, MASTER_BANDS, withBand } from "./limits";
import { MasterSlider } from "./MasterSlider";
import type { MasterCompressor, MasterTrackSettings } from "./types";

interface Props {
  label: string; settings: MasterTrackSettings; manual: boolean; disabled: boolean;
  onChange: (settings: MasterTrackSettings) => void; onReset: () => void;
}

/** Compression and three bands for one track, the finer settings behind details. Reset returns to the proposal. */
export function MasterTrackControls({ label, settings, manual, disabled, onChange, onReset }: Props) {
  const { t, language } = useI18n();
  const number = (value: number, signed = false) =>
    value.toLocaleString(language, { maximumFractionDigits: 1, signDisplay: signed ? "exceptZero" : "auto" });
  const compressor = settings.compressor, equalizer = settings.equalizer;
  const compress = (change: Partial<MasterCompressor>) => onChange({ ...settings, compressor: { ...compressor, ...change } });
  return <fieldset className="master-track" disabled={disabled}>
    <legend>{label} <small>{t(manual ? "master_manual" : "master_proposed")}</small></legend>
    <MasterSlider label={t("master_compression")} value={compressor.ratio} range={COMPRESSOR_LIMITS.ratio} step={0.1}
      text={compressor.ratio > 1 ? `${number(compressor.ratio)}:1` : t("master_off")} onChange={ratio => compress({ ratio })} />
    {MASTER_BANDS.map(band => <MasterSlider key={band} label={t(`master_${band}`)} value={equalizer[band].gain} range={GAIN_LIMITS} step={0.5}
      text={`${number(equalizer[band].gain, true)} dB`} onChange={gain => onChange(withBand(settings, band, { gain }))} />)}
    <details>
      <summary>{t("master_details")}</summary>
      <MasterSlider label={t("master_threshold")} value={compressor.threshold} range={COMPRESSOR_LIMITS.threshold} step={1}
        text={`${number(compressor.threshold, true)} dB`} onChange={threshold => compress({ threshold })} />
      <MasterSlider label={t("master_attack")} value={compressor.attack_ms} range={COMPRESSOR_LIMITS.attack_ms} step={1}
        text={`${number(compressor.attack_ms)} ms`} onChange={attack_ms => compress({ attack_ms })} />
      <MasterSlider label={t("master_release")} value={compressor.release_ms} range={COMPRESSOR_LIMITS.release_ms} step={10}
        text={`${number(compressor.release_ms)} ms`} onChange={release_ms => compress({ release_ms })} />
      {MASTER_BANDS.map(band => <MasterSlider key={band} label={`${t(`master_${band}`)} · ${t("master_frequency")}`} value={equalizer[band].frequency}
        range={FREQUENCY_LIMITS[band]} step={1} logarithmic text={`${number(equalizer[band].frequency)} Hz`}
        onChange={frequency => onChange(withBand(settings, band, { frequency }))} />)}
    </details>
    {manual && <button type="button" className="sek" onClick={onReset}>{t("master_reset")}</button>}
  </fieldset>;
}

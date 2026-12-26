import { useI18n } from "../react/i18n";
import { MixerKnob } from "../react/stems/MixerControls";
import { COMPRESSOR_LIMITS, FREQUENCY_LIMITS, GAIN_LIMITS, MASTER_BANDS, NEUTRAL_TRANSIENTS, TRANSIENT_LIMITS, withBand } from "./limits";
import { MasterSlider } from "./MasterSlider";
import type { MasterCompressor, MasterTrackSettings, MasterTransients } from "./types";

interface Props {
  label: string; settings: MasterTrackSettings; manual: boolean; disabled: boolean;
  /** Only the drums shape their hits. */
  shapesHits: boolean;
  onChange: (settings: MasterTrackSettings) => void; onReset: () => void;
}

/**
 * Compression and three bands for one track, attack and sustain of the hits for the drums, the finer settings behind
 * details. Reset returns to the proposal.
 */
export function MasterTrackControls({ label, settings, manual, disabled, shapesHits, onChange, onReset }: Props) {
  const { t, language } = useI18n();
  const number = (value: number, signed = false) =>
    value.toLocaleString(language, { maximumFractionDigits: 1, signDisplay: signed ? "exceptZero" : "auto" });
  const compressor = settings.compressor, equalizer = settings.equalizer;
  const compress = (change: Partial<MasterCompressor>) => onChange({ ...settings, compressor: { ...compressor, ...change } });
  const transients = settings.transients ?? NEUTRAL_TRANSIENTS;
  const shape = (change: Partial<MasterTransients>) => onChange({ ...settings, transients: { ...transients, ...change } });
  const hits = shapesHits ? (["attack", "sustain"] as const) : [];
  return <fieldset className="master-track" disabled={disabled}>
    <legend className="sr-only">{label}</legend>
    <small>{t(manual ? "master_manual" : "master_proposed")}</small>
    <div className="master-track-knobs">
      <MixerKnob caption={t("master_compression")} label={t("master_compression")} value={compressor.ratio}
        min={COMPRESSOR_LIMITS.ratio[0]} max={COMPRESSOR_LIMITS.ratio[1]} neutral={1} step={0.1} stepped disabled={disabled}
        format={ratio => ratio > 1 ? `${number(ratio)}:1` : t("master_off")} change={ratio => compress({ ratio })} />
      {MASTER_BANDS.map(band => <MixerKnob key={band} caption={t(`master_${band}`)} label={t(`master_${band}`)} value={equalizer[band].gain}
        min={GAIN_LIMITS[0]} max={GAIN_LIMITS[1]} neutral={0} step={0.5} stepped disabled={disabled}
        format={gain => `${number(gain, true)} dB`} change={gain => onChange(withBand(settings, band, { gain }))} />)}
    </div>
    {hits.map(part => <MasterSlider key={part} label={t(`master_hits_${part}`)} value={transients[part]} range={TRANSIENT_LIMITS} step={0.1}
      text={`${number(transients[part], true)} dB`} onChange={amount => shape({ [part]: amount })} />)}
    <details>
      <summary tabIndex={disabled ? -1 : undefined} onClick={disabled ? event => event.preventDefault() : undefined}>
        {t("master_details")}
      </summary>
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

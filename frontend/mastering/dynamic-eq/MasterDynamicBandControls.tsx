import { useI18n } from "../../react/i18n";
import { DYNAMIC_LIMITS } from "../limits";
import { MasterSlider } from "../MasterSlider";
import type { MasterDynamicBand } from "../types";

interface Props { label: string; band: MasterDynamicBand; onChange: (band: MasterDynamicBand) => void; onRemove: () => void }

/** Where one band listens, from which level on it lowers this range and how far at most. */
export function MasterDynamicBandControls({ label, band, onChange, onRemove }: Props) {
  const { t, language } = useI18n();
  const number = (value: number, signed = false) =>
    value.toLocaleString(language, { maximumFractionDigits: 1, signDisplay: signed ? "exceptZero" : "auto" });
  return <fieldset className="master-dynamic-band">
    <legend className="lbl">{label}</legend>
    <MasterSlider label={t("master_frequency")} value={band.frequency} range={DYNAMIC_LIMITS.frequency} step={1} logarithmic
      text={`${number(band.frequency)} Hz`} onChange={frequency => onChange({ ...band, frequency })} />
    <MasterSlider label={t("master_dynamic_eq_q")} value={band.q} range={DYNAMIC_LIMITS.q} step={0.1}
      text={number(band.q)} onChange={q => onChange({ ...band, q })} />
    <MasterSlider label={t("master_dynamic_eq_threshold")} value={band.threshold} range={DYNAMIC_LIMITS.threshold} step={0.5}
      text={`${number(band.threshold, true)} dB`} onChange={threshold => onChange({ ...band, threshold })} />
    <MasterSlider label={t("master_dynamic_eq_reduction")} value={band.reduction} range={DYNAMIC_LIMITS.reduction} step={0.5}
      text={`${number(band.reduction)} dB`} onChange={reduction => onChange({ ...band, reduction })} />
    <button type="button" className="sek mini" aria-label={`${t("master_dynamic_eq_remove")} · ${label}`} onClick={onRemove}>{t("master_dynamic_eq_remove")}</button>
  </fieldset>;
}

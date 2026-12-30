import { useI18n } from "../react/i18n";
import { NEUTRAL_TRANSIENTS, TRANSIENT_LIMITS } from "./limits";
import { MasterSlider } from "./MasterSlider";
import type { MasterTransients } from "./types";

interface Props { value?: MasterTransients; step: number; onChange: (value: MasterTransients) => void }

/** Attack and sustain of the hits of the song or its drums. Missing values are neutral. */
export function MasterHits({ value = NEUTRAL_TRANSIENTS, step, onChange }: Props) {
  const { t, language } = useI18n();
  const text = (level: number) => `${level.toLocaleString(language, { maximumFractionDigits: 1, signDisplay: "exceptZero" })} dB`;
  return (["attack", "sustain"] as const).map(part => <MasterSlider key={part} label={t(`master_hits_${part}`)} value={value[part]}
    range={TRANSIENT_LIMITS} step={step} text={text(value[part])} onChange={level => onChange({ ...value, [part]: level })} />);
}

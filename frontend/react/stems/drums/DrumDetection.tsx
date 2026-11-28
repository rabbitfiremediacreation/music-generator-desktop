import { drumPads, padIndex, type DrumDetection as Detection, type DrumPad } from "../../../drums";
import { useI18n } from "../../i18n";

/** One sensitivity slider per lane; the open hi-hat value shifts the open/closed split. */
export function DrumDetection({ detection, detecting, disabled, onChange }: {
  detection: Detection; detecting: boolean; disabled: boolean; onChange: (pad: DrumPad, value: number) => void;
}) {
  const { t } = useI18n();
  return <fieldset className="drum-detection" disabled={disabled}>
    <legend>{t("drum_sensitivity")}</legend>
    {drumPads.map(pad => {
      const value = detection.sensitivity[padIndex(pad)];
      return <label key={pad} className="field">
        <span>{t(`drum_pad_${pad}`)} <output>{value}</output></span>
        <input type="range" min={0} max={100} step={1} value={value}
          onChange={event => onChange(pad, Number(event.target.value))} />
      </label>;
    })}
    {detecting && <span className="small" role="status">{t("drum_detecting")}</span>}
  </fieldset>;
}

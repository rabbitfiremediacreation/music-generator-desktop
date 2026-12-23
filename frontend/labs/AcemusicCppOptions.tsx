import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import type { Quantization } from "./api";
import { weightsText } from "./weights-messages";

const quantizations: Quantization[] = ["Q8_0", "BF16"];

export interface AcemusicCppChoice { quantization: Quantization; low_vram: boolean }

export const defaultOptions: AcemusicCppChoice = { quantization: "Q8_0", low_vram: false };

/** Both options keep the names that acemusic.cpp gives them. */
export function AcemusicCppOptions({ options, update }: { options: AcemusicCppChoice; update: (patch: Partial<AcemusicCppChoice>) => void }) {
  const text = weightsText(useI18n().language);
  return <details className="labs-details">
    <summary>{text.options}</summary>
    <label className="field"><span className="lbl">{text.heading}</span>
      <select name="quantization" value={options.quantization} onChange={event => update({ quantization: event.currentTarget.value as Quantization })}>
        {quantizations.map(name => <option key={name} value={name}>{name}</option>)}
      </select>
    </label>
    <Switch name="low_vram" label="Low VRAM" checked={options.low_vram} onChange={event => update({ low_vram: event.currentTarget.checked })} />
    <p className="small">{text.options_hint}</p>
  </details>;
}

import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import type { Quantization } from "./api";
import { weightsText } from "./weights-messages";
import { WeightsSelect } from "./WeightsSelect";

const quantizations: Quantization[] = ["BF16", "Q8_0", "Q6_K", "Q5_K_M"];

export interface AcemusicCppChoice { quantization: Quantization; low_vram: boolean }

export const defaultOptions: AcemusicCppChoice = { quantization: "Q8_0", low_vram: false };

/** Both options keep the names that acemusic.cpp gives them. */
export function AcemusicCppOptions({ options, update }: { options: AcemusicCppChoice; update: (patch: Partial<AcemusicCppChoice>) => void }) {
  const text = weightsText(useI18n().language);
  return <details className="labs-details">
    <summary>{text.options}</summary>
    <WeightsSelect engine="labs_acemusic_cpp" field="quantization" label={text.heading}
      names={quantizations} value={options.quantization} onChange={quantization => update({ quantization })} />
    <p className="small">{text.quantization_hint}</p>
    <p className="small">{text.size_hint}</p>
    <Switch name="low_vram" label="Low VRAM" checked={options.low_vram} onChange={event => update({ low_vram: event.currentTarget.checked })} />
    <p className="small">{text.low_vram_hint}</p>
  </details>;
}

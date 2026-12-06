import { Switch } from "../Switch";
import { InferenceSlider } from "../react/generation/InferenceSlider";
import type { MagentaOptions } from "./options";
import { magentaText } from "./messages";
import "./fields.css";

export function magentaOptionsError(options: MagentaOptions): keyof ReturnType<typeof magentaText> | undefined {
  if (options.temperature !== undefined && !(options.temperature >= 0 && options.temperature <= 5)) return "magenta_invalid_options";
  if (options.top_k !== undefined && !(options.top_k >= 1 && options.top_k <= 1024)) return "magenta_invalid_options";
  if (options.cfg_musiccoca !== undefined && !(options.cfg_musiccoca >= 0 && options.cfg_musiccoca <= 20)) return "magenta_invalid_options";
}

export function MagentaFields({ options, onChange, language, embedded = false }: {
  options: MagentaOptions; onChange: (options: MagentaOptions) => void; language: string; embedded?: boolean;
}) {
  const t = magentaText(language);
  const fields = <>
    <div className="inference-grid">
      <InferenceSlider name="temperature" label={t.temperature} min={0} max={5} step={0.05} defaultValue={1} size="S" value={options.temperature}
        onChange={temperature => onChange({ ...options, temperature })} />
      <InferenceSlider name="top_k" label={t.top_k} min={1} max={1024} defaultValue={100} size="M" value={options.top_k}
        onChange={top_k => onChange({ ...options, top_k })} />
      <InferenceSlider name="cfg_musiccoca" label={t.cfg_musiccoca} min={0} max={20} step={0.1} defaultValue={3} size="M" value={options.cfg_musiccoca}
        onChange={cfg_musiccoca => onChange({ ...options, cfg_musiccoca })} />
    </div>
    <Switch name="drumless" label={t.drumless} checked={options.drumless === true}
      onChange={event => onChange({ ...options, drumless: event.currentTarget.checked })} />
  </>;
  return embedded ? fields : <details className="magenta-fields">
    <summary>{t.settings}</summary>{fields}
    <button className="sek secondary" type="button" onClick={() => onChange({})}>{t.reset}</button>
  </details>;
}

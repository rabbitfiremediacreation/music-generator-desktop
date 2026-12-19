import { useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import type { LoraAdapter, LoraUse, ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { loraFamily, loraName, loraTarget } from "../models/lora-labels";
import { InferenceSlider } from "./InferenceSlider";

/** Strengths the engine of this family accepts. */
function strengthRange(family?: string) {
  return family === "ace-music-flash" ? { min: 0.05, max: 2 } : { min: 0, max: 4 };
}

export function LoraFields({ selection, value, onChange, nar, onNarChange }: {
  selection?: ModelSelection | null;
  value?: LoraUse;
  onChange: (value: LoraUse | undefined) => void;
  nar?: LoraUse;
  onNarChange?: (value: LoraUse | undefined) => void;
}) {
  const catalog = useQuery({ queryKey: ["models", "catalog"], queryFn: backend.modelCatalog, networkMode: "always", retry: false });
  const family = loraFamily(catalog.data, selection);
  const adapters = (catalog.data?.loras ?? []).filter(adapter => adapter.base === family && adapter.verified);
  if (!adapters.length && !value) return null;
  const selected = adapters.find(adapter => adapter.id === value?.id);
  const narAdapters = adapters.filter(adapter => adapter.yue_stage === "nar");
  return <>
    <AdapterSelection label="LoRA" range={strengthRange(family)} adapters={adapters} value={value} onChange={next => {
      onChange(next);
      if (adapters.find(adapter => adapter.id === next?.id)?.yue_stage !== "ar") onNarChange?.(undefined);
    }} />
    {selected?.yue_stage === "ar" && onNarChange && (nar || narAdapters.length > 0) &&
      <AdapterSelection label="NAR LoRA" range={strengthRange(family)} adapters={narAdapters} value={nar} onChange={onNarChange} />}
  </>;
}

function AdapterSelection({ label, range, adapters, value, onChange }: {
  label: string; range: { min: number; max: number }; adapters: LoraAdapter[]; value?: LoraUse; onChange: (value: LoraUse | undefined) => void;
}) {
  const { language } = useI18n();
  const de = language === "de";
  const missing = value && !adapters.some(adapter => adapter.id === value.id);
  return <>
    <label className="field"><span className="lbl">{label}</span>
      <select value={value?.id ?? ""} onChange={event => {
        const id = event.currentTarget.value;
        onChange(id ? { id, scale: value?.scale ?? 1 } : undefined);
      }}>
        <option value="">{de ? "Ohne LoRA" : "No LoRA"}</option>
        {missing && <option value={value.id} disabled>{de ? "Gespeicherte Revision nicht verfügbar" : "Saved revision unavailable"}</option>}
        {adapters.map(adapter => <option key={adapter.id} value={adapter.id}>{loraName(adapter)} · {loraTarget(adapter)} · {adapter.source.revision.slice(0, 7)}</option>)}
      </select>
    </label>
    {value && !missing && <InferenceSlider name={label === "LoRA" ? "lora_scale" : "nar_lora_scale"} label={de ? `${label}-Stärke` : `${label} strength`}
      {...range} step={0.05} value={value.scale} defaultValue={1} onChange={scale => onChange({ ...value, scale })} />}
  </>;
}

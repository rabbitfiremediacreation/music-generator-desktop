import { useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import type { LoraUse, ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { loraFamily, loraName } from "../models/lora-labels";
import { InferenceSlider } from "./InferenceSlider";

export function LoraFields({ selection, value, onChange }: {
  selection?: ModelSelection | null;
  value?: LoraUse;
  onChange: (value: LoraUse | undefined) => void;
}) {
  const { language } = useI18n();
  const de = language === "de";
  const catalog = useQuery({ queryKey: ["models", "catalog"], queryFn: backend.modelCatalog, networkMode: "always", retry: false });
  const family = loraFamily(catalog.data, selection);
  const adapters = (catalog.data?.loras ?? []).filter(adapter => adapter.base === family && adapter.verified);
  if (!adapters.length && !value) return null;
  const missing = value && !adapters.some(adapter => adapter.id === value.id);
  return <>
    <label className="field"><span className="lbl">LoRA</span>
      <select value={value?.id ?? ""} onChange={event => {
        const id = event.currentTarget.value;
        onChange(id ? { id, scale: value?.scale ?? 1 } : undefined);
      }}>
        <option value="">{de ? "Ohne LoRA" : "No LoRA"}</option>
        {missing && <option value={value.id} disabled>{de ? "Gespeicherte Revision nicht verfügbar" : "Saved revision unavailable"}</option>}
        {adapters.map(adapter => <option key={adapter.id} value={adapter.id}>{loraName(adapter)} · {adapter.source.revision.slice(0, 7)}</option>)}
      </select>
    </label>
    {value && !missing && <InferenceSlider name="lora_scale" label={de ? "LoRA-Stärke" : "LoRA strength"}
      min={0} max={4} step={0.05} value={value.scale} defaultValue={1} onChange={scale => onChange({ ...value, scale })} />}
  </>;
}

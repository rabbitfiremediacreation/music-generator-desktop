import type { ReactNode } from "react";
import { useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import { FlashLoraButton } from "../../flash/FlashLoraButton";
import { FLASH_PROVIDER } from "../../flash/profile";
import type { LoraAdapter, LoraUse, ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { loraFamily, loraName, loraTarget } from "../models/lora-labels";
import { InferenceSlider } from "./InferenceSlider";
import { LoraFormatNote } from "./LoraFormatNote";
import { TrainedLoraNote } from "./TrainedLoraNote";

/** Strengths the engine of this family accepts. */
function strengthRange(family?: string) {
  return family === FLASH_PROVIDER ? { min: 0.05, max: 2 } : { min: 0, max: 4 };
}

/** Local adapters are known by their name. Only two with the same name also need their checksum. */
function adapterLabel(adapter: LoraAdapter, choices: LoraAdapter[]) {
  const name = loraName(adapter);
  if (!adapter.source.local) return `${name} · ${loraTarget(adapter)} · ${adapter.source.revision.slice(0, 7)}`;
  const duplicate = choices.some(other => other.id !== adapter.id && loraName(other) === name);
  return duplicate ? `${name} · ${adapter.id.slice(0, 12)}` : name;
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
  const flash = family === FLASH_PROVIDER;
  const adapters = (catalog.data?.loras ?? []).filter(adapter => adapter.base === family && adapter.verified);
  if (!flash && !adapters.length && !value) return null;
  const selected = adapters.find(adapter => adapter.id === value?.id);
  const narAdapters = adapters.filter(adapter => adapter.yue_stage === "nar");
  return <>
    <AdapterSelection label="LoRA" range={strengthRange(family)} adapters={adapters} value={value}
      manage={flash && <FlashLoraButton catalog={catalog} />} onChange={next => {
        onChange(next);
        if (adapters.find(adapter => adapter.id === next?.id)?.yue_stage !== "ar") onNarChange?.(undefined);
      }} />
    {selected?.yue_stage === "ar" && onNarChange && (nar || narAdapters.length > 0) &&
      <AdapterSelection label="NAR LoRA" range={strengthRange(family)} adapters={narAdapters} value={nar} onChange={onNarChange} />}
    {selected && <LoraFormatNote catalog={catalog.data} selection={selection} />}
  </>;
}

function AdapterSelection({ label, range, adapters, value, onChange, manage }: {
  manage?: ReactNode;
  label: string; range: { min: number; max: number }; adapters: LoraAdapter[]; value?: LoraUse; onChange: (value: LoraUse | undefined) => void;
}) {
  const { language } = useI18n();
  const de = language === "de";
  const selected = adapters.find(adapter => adapter.id === value?.id), missing = value && !selected;
  const field = <label className="field"><span className="lbl">{label}</span>
    <select value={value?.id ?? ""} disabled={!value && !adapters.length} onChange={event => {
      const id = event.currentTarget.value;
      onChange(id ? { id, scale: value?.scale ?? 1 } : undefined);
    }}>
      <option value="">{de ? "Ohne LoRA" : "No LoRA"}</option>
      {missing && <option value={value.id} disabled>{de ? "Gespeicherte Revision nicht verfügbar" : "Saved revision unavailable"}</option>}
      {adapters.map(adapter => <option key={adapter.id} value={adapter.id}>{adapterLabel(adapter, adapters)}</option>)}
    </select>
  </label>;
  return <>
    {manage ? <div className="flash-lora-choice">{field}{manage}</div> : field}
    {value && !missing && <InferenceSlider name={label === "LoRA" ? "lora_scale" : "nar_lora_scale"} label={de ? `${label}-Stärke` : `${label} strength`}
      {...range} step={0.05} value={value.scale} defaultValue={1} onChange={scale => onChange({ ...value, scale })} />}
    {selected?.trained && <TrainedLoraNote trained={selected.trained} />}
  </>;
}

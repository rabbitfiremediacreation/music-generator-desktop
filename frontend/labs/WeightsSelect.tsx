import { useQueries } from "@tanstack/react-query";
import { formatBytes } from "../flash/format";
import { useI18n } from "../react/i18n";
import { labsStatusQuery, type LabsEngine, type LabsVariant } from "./api";

/** Offers weights under their original names, each with the size of its complete download. */
export function WeightsSelect<Field extends keyof LabsVariant, Name extends NonNullable<LabsVariant[Field]>>({ engine, field, label, names, value, onChange }: {
  engine: LabsEngine; field: Field; label: string; names: readonly Name[]; value: Name; onChange: (name: Name) => void;
}) {
  const { language } = useI18n();
  const states = useQueries({ queries: names.map(name => labsStatusQuery(engine, { [field]: name })) });
  return <label className="field"><span className="lbl">{label}</span>
    <select name={field} value={value} onChange={event => onChange(event.currentTarget.value as Name)}>
      {names.map((name, index) => {
        const bytes = states[index].data?.total_bytes;
        return <option key={name} value={name}>{bytes ? `${name} · ${formatBytes(bytes, language)}` : name}</option>;
      })}
    </select>
  </label>;
}

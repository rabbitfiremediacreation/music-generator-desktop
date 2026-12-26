import type { ModelCatalog, ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { aceModel } from "../models/lora-labels";

/** Tells that ACE-Step loses part of a LoRA when it merges it into a Q4, Q5 or Q6 model. */
export function LoraFormatNote({ catalog, selection }: { catalog?: ModelCatalog; selection?: ModelSelection | null }) {
  const { language } = useI18n();
  const precision = aceModel(catalog, selection)?.precision;
  if (!precision || !/^Q[456]_K/.test(precision)) return null;
  return <p className="small">{language === "de"
    ? `Im Format ${precision} wirkt die LoRA schwächer und jeder Song dauert länger. Besser geeignet sind Q8_0 und BF16.`
    : `In the ${precision} format, the LoRA has a weaker effect and each song takes longer. Q8_0 and BF16 work better.`}</p>;
}

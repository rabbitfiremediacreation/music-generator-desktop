import { useId } from "react";
import { useI18n } from "../i18n";
import { describedBy, type TextBudget } from "./text-budget";
import { TextMeter } from "./TextMeter";

export function NegativePromptField({ planning, value, budget, onChange }: {
  planning?: boolean;
  value?: string;
  budget?: TextBudget | null;
  onChange: (value: string | undefined) => void;
}) {
  const { t, language } = useI18n();
  const id = useId();
  const de = language === "de";
  const label = de ? "Negativprompt" : "Negative prompt";
  const planningLabel = de ? "LM-Negativprompt" : "LM negative prompt";
  return <div className="field">
    <label className="lbl" htmlFor={id}>{planning ? planningLabel : label}</label>
    <textarea id={id} name={planning ? "lm_negative_prompt" : "negative_prompt"} rows={2} maxLength={8192}
      value={value ?? ""} aria-describedby={describedBy(`${id}-hint`, budget && `${id}-budget`)} onChange={event => onChange(event.currentTarget.value || undefined)} />
    <span className="small" id={`${id}-hint`}>{planning
      ? de ? "Merkmale, die das Sprachmodell bei der Audio-Code-Planung vermeiden soll. LM CFG muss über 1 liegen."
        : "Describe what the language model should avoid when planning audio codes. LM CFG must be above 1."
      : de ? "Beschreibe, welche Klänge bei der Audiosynthese vermieden werden sollen."
        : "Describe which sounds to avoid during audio synthesis."}</span>
    <TextMeter id={`${id}-budget`} label={t("text_budget_negative_label")} budget={budget} announce />
  </div>;
}

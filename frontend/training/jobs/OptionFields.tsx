import { useI18n } from "../../react/i18n";
import type { Options } from "./types";

type Field = [name: keyof Options, min: number, max: number];
/** The limits all trainers share. The backend checks them again. */
const fields: Field[] = [
  ["steps", 1, 1_000_000], ["rank", 1, 256], ["alpha", 1, 1024], ["learning_rate", 0.000001, 0.1],
  ["batch_size", 1, 64], ["seed", 0, 2 ** 32 - 1], ["checkpoint_every", 1, 1_000_000],
];

/** The raw options of the trainer for people who know them. */
export function OptionFields({ options, onChange }: { options: Options; onChange: (change: Partial<Options>) => void }) {
  const { t } = useI18n();
  return <details className="training-options">
    <summary>{t("training_advanced")}</summary>
    <div className="training-fields">
      {fields.map(([name, min, max]) => <label key={name} className="field">
        <span className="lbl">{t(`training_option_${name}`)}</span>
        <input type="number" required min={min} max={max} step={name === "learning_rate" ? "any" : 1}
          defaultValue={options[name]}
          onChange={({ currentTarget: field }) => { if (field.checkValidity()) onChange({ [name]: field.valueAsNumber }); }} />
      </label>)}
    </div>
  </details>;
}

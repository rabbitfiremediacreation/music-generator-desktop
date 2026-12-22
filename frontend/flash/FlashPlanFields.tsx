import { VOCAL_LANGUAGES } from "../react/generation/form-state";
import { useI18n } from "../react/i18n";
import { flashText } from "./messages";
import type { FlashOptions } from "./types";

const notes = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
const meters = { "4": "4/4", "3": "3/4", "6": "6/8", "2": "2/4" };

/** Tempo, key, meter and language. Without `automatic` every value has to be chosen, for engines that cannot. */
export function FlashPlanFields({ options, update, instrumental, automatic = true }: {
  options: FlashOptions; update: (patch: FlashOptions) => void; instrumental: boolean; automatic?: boolean;
}) {
  const { t, language } = useI18n();
  const text = flashText(language);
  const harmony = { major: language === "de" ? "Dur" : "major", minor: language === "de" ? "Moll" : "minor" };
  const keys = notes.flatMap(note => (["major", "minor"] as const).map(mode => ({ value: `${note} ${mode}`, label: `${note} ${harmony[mode]}` })));
  if (options.keyscale && !keys.some(key => key.value === options.keyscale)) keys.push({ value: options.keyscale, label: options.keyscale });
  const unset = automatic && <option value="">{text.auto}</option>;
  return <div className="inference-grid">
    <label className="field"><span className="lbl">{text.bpm}</span>
      <input name="flash_bpm" type="number" min={1} max={300} required={!automatic} placeholder={automatic ? text.auto : undefined} value={options.bpm ?? ""}
        onChange={event => update({ bpm: event.currentTarget.value === "" ? undefined : event.currentTarget.valueAsNumber })} />
    </label>
    <label className="field"><span className="lbl">{text.keyscale}</span>
      <select name="flash_keyscale" value={options.keyscale ?? ""} onChange={event => update({ keyscale: event.currentTarget.value || undefined })}>
        {unset}{keys.map(key => <option key={key.value} value={key.value}>{key.label}</option>)}
      </select>
    </label>
    <label className="field"><span className="lbl">{text.timesignature}</span>
      <select name="flash_timesignature" value={options.timesignature ?? ""} onChange={event => update({ timesignature: event.currentTarget.value || undefined })}>
        {unset}{Object.entries(meters).map(([value, label]) => <option key={value} value={value}>{label}</option>)}
      </select>
    </label>
    {!instrumental && <label className="field"><span className="lbl">{text.language}</span>
      <select name="flash_language" value={options.language ?? ""} onChange={event => update({ language: event.currentTarget.value || undefined })}>
        {unset}{VOCAL_LANGUAGES.map(code => <option key={code} value={code}>{t(code)}</option>)}
      </select>
    </label>}
  </div>;
}

import { useI18n } from "../i18n";
import type { KeySelection } from "./form-state";

const NOTES = [
  ["C", "C"], ["C#", "C# / Db"], ["D", "D"], ["D#", "D# / Eb"], ["E", "E"], ["F", "F"],
  ["F#", "F# / Gb"], ["G", "G"], ["G#", "G# / Ab"], ["A", "A"], ["A#", "A# / Bb"], ["B", "B"],
] as const;
const EQUIVALENTS: Record<string, string> = { Db: "C#", Eb: "D#", Gb: "F#", Ab: "G#", Bb: "A#", Cb: "B", Fb: "E", "B#": "C", "E#": "F" };
const HARMONIES = ["major", "minor"];

function pitchClass(note: string): string {
  const name = note[0].toUpperCase() + note.slice(1).toLowerCase().replace("♯", "#").replace("♭", "b");
  return EQUIVALENTS[name] ?? name;
}

function splitKey(value: string): { note: string; harmony: string; legacy?: string } {
  const match = /^([a-g][#b♯♭]?)\s+(.+)$/i.exec(value.trim());
  if (match) return { note: pitchClass(match[1]), harmony: match[2] };
  const shorthand = /^([a-g][#b♯♭]?)(m?)$/i.exec(value.trim());
  if (shorthand) return { note: pitchClass(shorthand[1]), harmony: shorthand[2] ? "minor" : "major" };
  return { note: "", harmony: "", legacy: value };
}

/** `unset` names the choice without a key, which leaves it to the model unless stated otherwise. */
export function KeyFields({ keyscale, unset, onChange }: { keyscale: KeySelection; unset?: string; onChange: (value: KeySelection) => void }) {
  const { language, t } = useI18n();
  const { note, harmony, legacy } = typeof keyscale === "string" ? splitKey(keyscale) : { ...keyscale, legacy: undefined };
  const harmonies = harmony && !HARMONIES.includes(harmony) ? [...HARMONIES, harmony] : HARMONIES;
  const de = language === "de";

  return <>
    <label className="field"><span className="lbl">{de ? "Grundton" : "Root note"}</span>
      <select name="key_note" value={legacy || note} required={Boolean(harmony)} onChange={event => {
        const next = event.currentTarget.value;
        onChange(next ? { note: next, harmony } : "");
      }}>
        <option value="">{unset ?? t("vt_auto")}</option>
        {NOTES.map(([note, label]) => <option key={note} value={note}>{label}</option>)}
        {legacy && <option value={legacy}>{legacy}</option>}
      </select>
    </label>
    <label className="field"><span className="lbl">{de ? "Harmonie" : "Harmony"}</span>
      <select name="key_harmony" value={harmony} required={Boolean(note)} onChange={event => {
        const next = event.currentTarget.value;
        onChange(next ? { note, harmony: next } : "");
      }}>
        <option value="">{unset ?? t("vt_auto")}</option>
        {harmonies.map(mode => <option key={mode} value={mode}>
          {de && mode === "major" ? "Dur" : de && mode === "minor" ? "Moll" : mode}
        </option>)}
      </select>
    </label>
  </>;
}

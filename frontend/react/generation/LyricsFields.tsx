import { useRef } from "react";
import { modelLabel } from "../../expert-mode";
import { useI18n } from "../i18n";
import { VOCAL_LANGUAGES, type FormValues } from "./form-state";
import { isInstrumentalLyrics, isInstrumentalMode, type LyricsMode } from "./lyrics-mode";
import { lyricsFormat } from "./lyrics-format";
import { describedBy, type SongTextBudget } from "./text-budget";
import { SongTextMeter } from "./SongTextMeter";
import "./lyrics-fields.css";

export type LyricValues = Pick<FormValues, "lyrics" | "lyricsMode" | "vocal_language">;

interface Props {
  values: LyricValues;
  update: (patch: Partial<LyricValues>) => void;
  mode: LyricsMode;
  modes: readonly LyricsMode[];
  provider?: string;
  autoModel?: string;
  vocalLanguage?: boolean;
  open: boolean;
  setOpen: (open: boolean) => void;
  idPrefix?: string;
  budget?: SongTextBudget;
}

export function LyricsFields({ values, update, mode, modes, provider, autoModel, vocalLanguage, open, setOpen, idPrefix = "", budget }: Props) {
  const { t, language } = useI18n();
  const textarea = useRef<HTMLTextAreaElement>(null);
  const de = language === "de";
  const id = `${idPrefix}lyrics`;
  const format = lyricsFormat(provider, de);
  const showLanguage = vocalLanguage && !isInstrumentalMode(mode);
  const labels = {
    custom: de ? "Eigener Text" : t("own_lyrics"),
    automatic: de ? "Automatisch schreiben lassen" : t("auto_lbl").slice(1, -1),
    instrumental: t("instrumental"),
    "experimental-instrumental": de ? "Instrumental (experimentell)" : "Instrumental (experimental)",
  };

  function insertSection(tag: string) {
    const field = textarea.current;
    if (!field) return;
    const before = values.lyrics.slice(0, field.selectionStart);
    const after = values.lyrics.slice(field.selectionEnd);
    const insert = `${before && !before.endsWith("\n") ? "\n\n" : ""}${tag}\n`;
    update({ lyrics: before + insert + after });
    requestAnimationFrame(() => {
      field.focus();
      field.setSelectionRange(before.length + insert.length, before.length + insert.length);
    });
  }

  return <details id={`${id}Box`} className="lyrics-settings" open={open} onInvalid={() => setOpen(true)}>
    <summary onClick={event => { event.preventDefault(); setOpen(!open); }}>
      <span>{t("lyrics")}</span><span id={`${id}Hint`} className="sumhint">{labels[mode]}</span>
    </summary>
    <div className="lyrics-settings-body">
      {(modes.length > 1 || showLanguage) && <div className="inference-grid">
        {modes.length > 1 && <label className="field">
          <span className="lbl">{de ? "Lyrics-Modus" : "Lyrics mode"}</span>
          <select name="lyrics_mode" value={mode} aria-describedby={mode === "experimental-instrumental" ? `${id}Experimental` : undefined} onChange={event => {
            const next = modes.find(value => value === event.currentTarget.value);
            if (next) update({ lyricsMode: next });
          }}>
            {modes.map(value => <option key={value} value={value}>{labels[value]}</option>)}
          </select>
        </label>}
        {showLanguage && <label className="field">
          <span className="lbl">{t("language")}</span>
          <select name="vocal_language" aria-label={t("language_aria")} value={values.vocal_language}
            onChange={event => update({ vocal_language: event.currentTarget.value })}>
            <option value="">{t("vt_auto")}</option>
            {VOCAL_LANGUAGES.map(code => <option key={code} value={code}>{t(code)}</option>)}
          </select>
        </label>}
      </div>}
      {mode === "experimental-instrumental" && <p className="small" id={`${id}Experimental`}>
        {de
          ? "Das Modell erhält Abschnittsmarken anstelle von Liedtext. Wortlose Stimmen und gelegentlich verständliche Wörter sind möglich."
          : "The model receives section tags in place of lyrics. Wordless vocals and occasional intelligible words are possible."}
      </p>}
      {mode === "automatic" && autoModel && <p className="small">
        {de ? "Schreibt den Text beim Generieren mit" : "Writes lyrics during generation using"} {modelLabel(autoModel, true)}.{" "}
        {de ? "Im Modellbrowser lässt sich das Sprachmodell im Expertenmodus ändern." : "Change the language model in the model browser in expert mode."}
      </p>}
      {mode === "custom" && <>
        <textarea ref={textarea} name="lyrics" aria-label={t("lyrics")} aria-describedby={describedBy(format.hint && `${id}Format`, budget?.text && `${id}Budget`)}
          required rows={7} value={values.lyrics} placeholder={format.placeholder}
          onChange={event => update({ lyrics: event.currentTarget.value })} onBlur={event => {
            if (modes.includes("instrumental") && isInstrumentalLyrics(event.currentTarget.value)) {
              update({ lyricsMode: "instrumental" });
            }
          }} />
        <SongTextMeter id={`${id}Budget`} budget={budget} announce={Boolean(budget?.description)} />
        {format.hint && <p className="small" id={`${id}Format`}>{format.hint}</p>}
        {format.tags.length > 0 && <div className="chips">
          {format.tags.map(tag => <button type="button" className="chip" key={tag} onClick={() => insertSection(tag)}>{tag}</button>)}
        </div>}
      </>}
    </div>
  </details>;
}

import { lyricsFormat } from "../react/generation/lyrics-format";
import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import type { ModelAbilities } from "../types";
import type { EasyDraft } from "./request";

/** Vocals on or off. Own lyrics are optional unless the model cannot write any. */
export function EasyLyrics({ abilities, vocals, lyrics, provider, onChange }: {
  abilities: ModelAbilities; vocals: boolean; lyrics: string; provider: string;
  onChange: (patch: Partial<EasyDraft>) => void;
}) {
  const { t, language } = useI18n();
  if (!abilities.lyrics) return <p className="small" role="note">{t("easy_instrumental_only")}</p>;
  const { placeholder } = lyricsFormat(provider, language === "de");
  return <>
    {abilities.instrumental && <Switch label={t("easy_vocals")} checked={vocals} onChange={event => onChange({ vocals: event.target.checked })} />}
    {vocals && <div className="field easy-lyrics">
      <label className="lbl" htmlFor="easy-lyrics">{t(abilities.lyrics_required ? "easy_lyrics_required" : "easy_lyrics")}</label>
      <textarea id="easy-lyrics" name="lyrics" rows={3} required={abilities.lyrics_required} value={lyrics} placeholder={placeholder}
        aria-describedby="easy-lyrics-hint" onChange={event => onChange({ lyrics: event.target.value })} />
      <span className="small" id="easy-lyrics-hint">{t(abilities.lyrics_required ? "easy_lyrics_needed_hint" : "easy_lyrics_hint")}</span>
    </div>}
  </>;
}

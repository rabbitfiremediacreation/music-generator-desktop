import type { StemNewLyrics, Track } from "../../stems";
import { VOCAL_LANGUAGES } from "../generation/form-state";
import { useI18n } from "../i18n";
import { firstVocal, VocalTrackField } from "./VocalTrackField";

/** Start with the first vocal track, which provides the melody. */
export function initialNewLyrics(tracks: Track[], language: string): StemNewLyrics {
  return { source: firstVocal(tracks), text: "", vocal_language: VOCAL_LANGUAGES.includes(language) ? language : "" };
}

export function NewLyricsFields({ value, tracks, disabled, onChange }: {
  value: StemNewLyrics; tracks: Track[]; disabled: boolean; onChange: (value: StemNewLyrics) => void;
}) {
  const { t } = useI18n();
  return <>
    <p className="small" role="note"><strong>{t("labs_new_lyrics_warning")}</strong></p>
    <VocalTrackField label={t("stem_new_lyrics_source")} value={value.source} tracks={tracks} disabled={disabled}
      onChange={source => onChange({ ...value, source })} />
    <label className="field">{t("language_aria")}<select value={value.vocal_language} disabled={disabled}
      onChange={event => onChange({ ...value, vocal_language: event.target.value })}>
      <option value="">{t("vt_auto")}</option>
      {VOCAL_LANGUAGES.map(code => <option key={code} value={code}>{t(code)}</option>)}
    </select></label>
    <label className="field">{t("stem_new_lyrics_text")}<textarea value={value.text} rows={7} maxLength={10000} required disabled={disabled}
      placeholder="[Chorus]" onChange={event => onChange({ ...value, text: event.target.value })} /></label>
    <p className="small">{t("stem_new_lyrics_hint")}</p>
  </>;
}

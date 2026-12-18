import { stemRole, type StemNewLyrics, type Track } from "../../stems";
import { trackGroup } from "../../stem-groups";
import { VOCAL_LANGUAGES } from "../generation/form-state";
import { useI18n } from "../i18n";

const audioRole = (track: Track) => track.replacement ?? track.role;

/** Start with the first vocal track, which provides the melody. */
export function initialNewLyrics(tracks: Track[], language: string): StemNewLyrics {
  const source = tracks.find(track => trackGroup(track.role) === "vocals") ?? tracks[0];
  return { source: source ? audioRole(source) : "", text: "", vocal_language: VOCAL_LANGUAGES.includes(language) ? language : "" };
}

export function NewLyricsFields({ value, tracks, disabled, onChange }: {
  value: StemNewLyrics; tracks: Track[]; disabled: boolean; onChange: (value: StemNewLyrics) => void;
}) {
  const { t } = useI18n();
  return <>
    <p className="small" role="note"><strong>{t("labs_new_lyrics_warning")}</strong></p>
    <label className="field">{t("stem_new_lyrics_source")}<select value={value.source} disabled={disabled}
      onChange={event => onChange({ ...value, source: event.target.value })}>
      {tracks.map(track => <option key={track.role} value={audioRole(track)}>
        {track.name === track.role ? stemRole(track.role, t) : track.name}</option>)}
    </select></label>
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

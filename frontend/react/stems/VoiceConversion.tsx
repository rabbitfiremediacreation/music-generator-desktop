import { useState, type FormEvent } from "react";
import { stemApi, stemError, type Track } from "../../stems";
import { useI18n } from "../i18n";
import { Dialog } from "../ui";
import type { useStemGeneration } from "./useStemGeneration";
import { useStemVoices } from "./useStemVoices";
import { VoiceImport } from "./VoiceImport";
import { VoiceRequirements } from "./VoiceRequirements";
import { firstVocal, VocalTrackField } from "./VocalTrackField";

const maxSemitones = 24;

/** Labs: let a vocal track sound like one of the user's own voices. The mixer shows the running conversion. */
export function VoiceConversion({ tracks, generation, onClose, onOpenEngines }: {
  tracks: Track[]; generation: ReturnType<typeof useStemGeneration>; onClose: () => void; onOpenEngines?: () => void;
}) {
  const { t } = useI18n();
  const library = useStemVoices();
  const [choice, setChoice] = useState("");
  const [source, setSource] = useState(() => firstVocal(tracks));
  const [semitones, setSemitones] = useState(0);
  const overview = library.overview.data;
  const voices = overview?.voices ?? [];
  const voice = voices.find(({ id }) => id === choice) ?? voices[0];
  const ready = overview?.engine_ready && voice && overview.models[voice.kind].installed && source && !generation.occupied;
  const failure = library.overview.error ?? library.installModel.error ?? library.add.error ?? library.remove.error;
  const message = failure ? stemError(failure, t) : "";

  function convert(event: FormEvent) {
    event.preventDefault();
    if (!ready) return;
    const request = { voice: voice.id, source, semitones };
    void generation.start({
      replaces: source,
      run: (project, onProgress) => stemApi.convertVoice(project, request, onProgress),
    });
    onClose();
  }

  return <Dialog open title={t("stem_voice_change")} onClose={onClose} className="stem-generate-dialog">
    <div className="col-title">{t("stem_voice_change")}</div>
    <div className="stem-generate-form">
      <p className="small" role="note"><strong>{t("labs_voices_warning")}</strong></p>
      {overview && <VoiceRequirements library={library} voices={overview} kind={voice?.kind}
        onOpenEngines={onOpenEngines && (() => { onClose(); onOpenEngines(); })} />}
      <form className="stem-generate-form" onSubmit={convert}>
        {voice ? <div className="stem-row stem-voice-choice">
          <label className="field">{t("stem_voice_select")}<select value={voice.id} onChange={event => setChoice(event.target.value)}>
            {voices.map(({ id, name }) => <option key={id} value={id}>{name}</option>)}
          </select></label>
          <button type="button" className="sek mini" disabled={library.remove.isPending}
            onClick={() => library.remove.mutate(voice.id)}>{t("stem_voice_remove")}</button>
        </div> : overview && <p className="small">{t("stem_voice_none")}</p>}
        <VocalTrackField label={t("stem_voice_source")} value={source} tracks={tracks} onChange={setSource} />
        <label className="field">{t("stem_voice_semitones")}<input type="number" min={-maxSemitones} max={maxSemitones} step={1} required
          value={Number.isNaN(semitones) ? "" : semitones} onChange={event => setSemitones(event.target.valueAsNumber)} /></label>
        <p className="small">{t("stem_voice_hint")}</p>
        <div className="stem-row">
          <button type="submit" className="aktion" disabled={!ready}>{t("stem_voice_start")}</button>
          <button type="button" className="sek" onClick={onClose}>{t("desktop_close")}</button>
        </div>
      </form>
      {overview && <VoiceImport library={library} open={!voices.length} onAdded={setChoice} />}
      {message && message !== "Operation cancelled" && <p className="err" role="alert">{message}</p>}
    </div>
  </Dialog>;
}

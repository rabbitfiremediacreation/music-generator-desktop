import { useState, type FormEvent } from "react";
import { useI18n } from "../i18n";
import type { StemVoiceLibrary } from "./useStemVoices";

/** Add an own voice. The file dialog only opens after the statement that the user may use it. */
export function VoiceImport({ library, open, onAdded }: { library: StemVoiceLibrary; open: boolean; onAdded: (id: string) => void }) {
  const { t } = useI18n();
  const [name, setName] = useState("");
  const [confirmed, setConfirmed] = useState(false);
  const { add } = library;

  function pick(event: FormEvent) {
    event.preventDefault();
    if (!confirmed || add.isPending) return;
    add.mutate({ title: t("stem_voice_add"), name: name.trim(), confirmed }, {
      onSuccess: voice => {
        if (!voice) return;
        setName("");
        setConfirmed(false);
        onAdded(voice.id);
      },
    });
  }

  return <details open={open}>
    <summary>{t("stem_voice_add")}</summary>
    <form className="stem-generate-form" onSubmit={pick}>
      <p className="small">{t("stem_voice_files_hint")}</p>
      <label className="field">{t("stem_voice_name_field")}<input value={name} maxLength={60} disabled={add.isPending}
        onChange={event => setName(event.target.value)} /></label>
      <label className="stem-voice-consent"><input type="checkbox" checked={confirmed} disabled={add.isPending}
        onChange={event => setConfirmed(event.target.checked)} /> {t("stem_voice_confirm")}</label>
      <div className="stem-row">
        <button type="submit" className="sek" disabled={!confirmed || add.isPending}>{t(add.isPending ? "stem_voice_checking" : "stem_voice_pick")}</button>
      </div>
    </form>
  </details>;
}

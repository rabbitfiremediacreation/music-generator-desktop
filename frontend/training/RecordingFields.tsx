import { useState } from "react";
import { VOCAL_LANGUAGES, keyscaleForRequest, type KeySelection } from "../react/generation/form-state";
import { KeyFields } from "../react/generation/KeyFields";
import { useI18n } from "../react/i18n";
import { trainingApi } from "./api";
import { ChoiceField } from "./ChoiceField";
import { CommitField } from "./CommitField";
import { useTrainingChange, useTrainingRefresh } from "./data";
import type { Recording, RecordingChange } from "./types";
import { ErrorState } from "../react/ui";

/** What is known about the music of a recording. All of it is optional except for the name. */
export function RecordingFields({ recording: { id, name, language, bpm, key } }: { recording: Recording }) {
  const { t } = useI18n(), refresh = useTrainingRefresh();
  const update = (change: RecordingChange) => trainingApi.updateRecording(id, change).then(refresh);
  const languages = [...new Set([...VOCAL_LANGUAGES, language])].filter(Boolean);
  return <div className="training-fields">
    <CommitField label={t("training_recording_name")} value={name} maxLength={120} onSave={name => update({ name })} />
    <ChoiceField label={t("training_language")} value={language}
      options={[["", t("training_unknown")], ...languages.map((code): [string, string] => [code, t(code)])]} onSave={language => update({ language })} />
    <CommitField label={t("training_tempo")} type="number" min={0} max={300} step={1} placeholder={t("training_unknown")} value={bpm ? String(bpm) : ""}
      onSave={bpm => update({ bpm: Math.round(Number(bpm)) })} />
    <KeyChoice value={key} onSave={key => update({ key })} />
  </div>;
}

/** A key counts once both its note and its harmony are chosen. */
function KeyChoice({ value, onSave }: { value: string; onSave: (key: string) => Promise<unknown> }) {
  const { t } = useI18n(), [draft, setDraft] = useState<KeySelection>();
  const save = useTrainingChange(onSave);
  const change = (next: KeySelection) => {
    const key = keyscaleForRequest(next);
    setDraft(next);
    if (key || next === "") save.mutate(key, { onSuccess: () => setDraft(undefined) });
  };
  return <>
    <KeyFields keyscale={draft ?? value} unset={t("training_unknown")} onChange={change} />
    {save.error && <ErrorState error={save.error} />}
  </>;
}

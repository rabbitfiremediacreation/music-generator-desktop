import { confirm } from "@tauri-apps/plugin-dialog";
import { useId, useState } from "react";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { audioTime } from "../song-result";
import { trainingApi } from "./api";
import { ChoiceField } from "./ChoiceField";
import { useTrainingChange, useTrainingRefresh } from "./data";
import { Issues } from "./Issues";
import { RecordingDetails } from "./RecordingDetails";
import type { Recording, Split, UsageRight } from "./types";

const RIGHTS: UsageRight[] = ["own", "permission", "public_domain"];
const SPLITS: Split[] = ["train", "held_out"];

/** A recording with the two decisions every one needs. Everything else opens on demand. */
export function RecordingCard({ recording, active }: { recording: Recording; active: boolean }) {
  const { t } = useI18n(), refresh = useTrainingRefresh(), [open, setOpen] = useState(false), title = useId(), details = useId();
  const { id, name, seconds, usage_right, split, trains_only, issues, clips } = recording;
  const clipIssues = [...new Set(clips.flatMap(clip => clip.issues))];
  const remove = useTrainingChange(async () => {
    const sure = await confirm(t("training_remove_recording_sure", name), { title: t("training_remove_recording"), kind: "warning" });
    if (sure) await trainingApi.removeRecording(id);
  });
  return <li className="queue-card training-recording" aria-labelledby={title}>
    <div className="training-recording-head">
      <h2 id={title}>{name}</h2>
      <span className="small">{audioTime(seconds)}</span>
      <button type="button" className="sek" aria-expanded={open} aria-controls={details} aria-describedby={title} onClick={() => setOpen(!open)}>{t("training_edit")}</button>
      <button type="button" className="sek" aria-describedby={title} disabled={remove.isPending} onClick={() => remove.mutate()}>{t("training_remove")}</button>
    </div>
    <div className="training-fields">
      <ChoiceField label={t("training_usage_right")} value={usage_right ?? ""} open={t("training_right_choose")}
        options={RIGHTS.map(right => [right, t(`training_right_${right}`)])}
        onSave={right => trainingApi.updateRecording(id, { usage_right: right as UsageRight }).then(refresh)} />
      <ChoiceField label={t("training_split")} value={split} options={SPLITS.map(side => [side, t(`training_split_${side}`)])}
        onSave={side => trainingApi.updateRecording(id, { split: side as Split }).then(refresh)} />
    </div>
    {trains_only && <p className="training-license">{t("training_flash_only")}</p>}
    <Issues issues={open ? issues : [...issues, ...clipIssues]} />
    {remove.error && <ErrorState error={remove.error} />}
    <div id={details}>{open && <RecordingDetails recording={recording} active={active} />}</div>
  </li>;
}

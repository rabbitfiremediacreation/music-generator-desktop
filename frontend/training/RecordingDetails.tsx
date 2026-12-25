import { useQuery } from "@tanstack/react-query";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { trainingApi } from "./api";
import { ClipEditor } from "./ClipEditor";
import { recordingAudioQuery, useTrainingChange } from "./data";
import { RecordingFields } from "./RecordingFields";
import type { Recording } from "./types";
import { useClipPlayer } from "./useClipPlayer";

/** The facts, the player and the clips of an opened recording. */
export function RecordingDetails({ recording, active }: { recording: Recording; active: boolean }) {
  const { t } = useI18n();
  const audio = useQuery(recordingAudioQuery(recording.id));
  const player = useClipPlayer(active);
  const add = useTrainingChange(() => trainingApi.addClip(recording.id));
  return <div className="training-details">
    <RecordingFields recording={recording} />
    {audio.error && <ErrorState error={audio.error} retry={() => void audio.refetch()} />}
    {player.failed && <ErrorState error="training_audio_missing" />}
    {audio.data && <audio controls preload="metadata" src={audio.data.url} aria-label={recording.name} {...player.bind} />}
    {recording.clips.map((clip, index) => <ClipEditor key={clip.id} clip={clip} number={index + 1} seconds={recording.seconds}
      peaks={audio.data?.peaks ?? []} only={recording.clips.length === 1} player={player} />)}
    {add.error && <ErrorState error={add.error} />}
    <button type="button" className="sek" disabled={add.isPending} onClick={() => add.mutate()}>{t("training_add_clip")}</button>
  </div>;
}

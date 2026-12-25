import { useId } from "react";
import { useI18n } from "../react/i18n";
import { Waveform } from "../react/stems/Waveform";
import { ErrorState } from "../react/ui";
import { trainingApi } from "./api";
import { CommitField } from "./CommitField";
import { useTrainingChange, useTrainingRefresh } from "./data";
import { Issues } from "./Issues";
import { SplitClip } from "./SplitClip";
import type { Clip, ClipChange } from "./types";
import type { ClipPlayer } from "./useClipPlayer";

/** Hundredths are exact enough to cut by ear and stay readable. */
const shown = (seconds: number) => String(Math.round(seconds * 100) / 100);

/** One section of a recording with its borders, its description and its lyrics. */
export function ClipEditor({ clip, number, seconds, peaks, only, player }: {
  clip: Clip; number: number; seconds: number; peaks: number[];
  /** A recording keeps at least one clip. */
  only: boolean; player: ClipPlayer;
}) {
  const { t } = useI18n(), title = useId(), refresh = useTrainingRefresh();
  const update = (change: ClipChange) => trainingApi.updateClip(clip.id, change).then(refresh);
  const inside = (second: number) => Math.min(seconds, Math.max(0, second));
  const cut = useTrainingChange((change: ClipChange) => trainingApi.updateClip(clip.id, change));
  const remove = useTrainingChange(() => trainingApi.removeClip(clip.id));
  const error = cut.error ?? remove.error;
  return <section className="training-clip" aria-labelledby={title}>
    <div className="training-clip-head">
      <h3 id={title}>{t("training_clip", number)}</h3>
      {!only && <button type="button" className="sek" disabled={remove.isPending} onClick={() => remove.mutate()}>{t("training_remove_clip")}</button>}
    </div>
    <Waveform peaks={peaks} from={clip.start / seconds} to={clip.end / seconds} label={t("training_waveform", shown(clip.start), shown(clip.end))} />
    <div className="training-actions">
      <button type="button" className="sek" onClick={() => player.play(clip)}>{t("training_play")}</button>
      <button type="button" className="sek" onClick={() => cut.mutate({ start: inside(player.position()) })}>{t("training_start_here")}</button>
      <button type="button" className="sek" onClick={() => cut.mutate({ end: inside(player.position()) })}>{t("training_end_here")}</button>
    </div>
    <div className="training-fields">
      <CommitField label={t("training_start")} type="number" min={0} max={seconds} step={0.01} value={shown(clip.start)} onSave={start => update({ start: inside(Number(start)) })} />
      <CommitField label={t("training_end")} type="number" min={0} max={seconds} step={0.01} value={shown(clip.end)} onSave={end => update({ end: inside(Number(end)) })} />
    </div>
    <CommitField label={t("training_caption")} type="lines" placeholder={t("training_caption_hint")} value={clip.caption} onSave={caption => update({ caption })} />
    <CommitField label={t("training_lyrics")} type="lines" value={clip.lyrics} onSave={lyrics => update({ lyrics })} />
    <Issues issues={clip.issues} />
    {error && <ErrorState error={error} />}
    <SplitClip clip={clip} />
  </section>;
}

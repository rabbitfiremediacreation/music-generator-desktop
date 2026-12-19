import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { useGenerationAdmission } from "../react/generation/admission";
import { useI18n } from "../react/i18n";
import { usePlayer } from "../react/player";
import { songDuration } from "../song-result";
import type { Song } from "../types";
import { FlashArrange } from "./FlashArrange";
import { FlashExtend, FlashExtended } from "./FlashExtend";
import { FlashScoreMidi } from "./FlashScoreMidi";
import { FlashSectionChoice } from "./FlashSectionChoice";
import { flashText } from "./messages";
import { reusedFlashOptions } from "./options";
import { FlashRenditions } from "./FlashRenditions";
import { flashResult } from "./profile";
import { FlashOrigin } from "./FlashVersion";
import "./flash.css";

function FlashScore({ song, score, onReuse }: { song: Song; score: string; onReuse: () => void }) {
  const text = flashText(useI18n().language);
  const copy = useMutation({ mutationFn: () => navigator.clipboard.writeText(score) });
  return <details className="flash-score">
    <summary>{text.score_show}</summary>
    <pre className="lyr" tabIndex={0}>{score}</pre>
    <div className="flash-live-actions">
      <button type="button" className="sek mini" onClick={() => copy.mutate()}>{text.score_copy}</button>
      <button type="button" className="sek mini" onClick={onReuse}>{text.score_reuse}</button>
      {copy.isSuccess && <span className="small" role="status">{text.score_copied}</span>}
    </div>
    <FlashScoreMidi song={song} />
  </details>;
}

/** Queue another version that keeps the beginning of this recording. */
function FlashRetake({ song, duration }: { song: Song; duration: number }) {
  const { t, language } = useI18n(), player = usePlayer(), admission = useGenerationAdmission();
  const text = flashText(language);
  const [value, setValue] = useState("");
  const seconds = Number(value);
  const valid = value !== "" && seconds >= 1 && seconds < duration;
  const start = useMutation({
    mutationFn: () => admission.start({
      ...song.params, title: song.title ?? "", folder_id: song.folder_id, group_id: song.group_id, seed: -1, variants: 1,
      instrumental: song.params.instrumental === true || song.lyrics === "[Instrumental]",
      flash: { ...reusedFlashOptions(song), retake: { song_id: song.id, seconds } },
    }),
  });
  return <details className="flash-retake">
    <summary>{text.retake}</summary>
    <p className="small">{text.retake_hint}</p>
    <FlashSectionChoice song={song} onChoose={seconds => setValue(seconds.toFixed(1))} />
    <div className="flash-live-actions">
      <label className="field"><span className="lbl">{text.retake_seconds}</span>
        <input type="number" min={1} max={Math.floor(duration * 10) / 10} step={0.1} value={value} onChange={event => setValue(event.currentTarget.value)} />
      </label>
      {player.song?.id === song.id && <button type="button" className="sek mini"
        onClick={() => setValue((player.engine.current?.getCurrentTime() ?? 0).toFixed(1))}>{text.retake_position}</button>}
      <button type="button" className="sek mini" disabled={!valid || admission.busy || start.isPending} onClick={() => start.mutate()}>{text.retake_start}</button>
    </div>
    {start.data && <p className="small" role="status">{text.retake_queued}</p>}
    {start.error && <p className="setup-error" role="alert">{modelErrorText(start.error, t)}</p>}
  </details>;
}

export function FlashSongDetails({ song, onReuse }: { song: Song; onReuse: (song: Song) => void }) {
  const { language } = useI18n();
  const text = flashText(language);
  const result = flashResult(song), duration = songDuration(song), retake = song.params.flash?.retake;
  if (!result || song.status !== "done") return null;
  return <div className="flash-song">
    <FlashRenditions song={song} />
    {result.draft && <p className="small" role="note"><strong>{text.draft}</strong> · {text.draft_hint}</p>}
    {retake && !retake.extend && <p className="small">{text.retake_of(retake.seconds.toLocaleString(language))}</p>}
    <FlashExtended song={song} />
    <FlashOrigin options={song.params.flash} />
    {result.score && <FlashScore song={song} score={result.score}
      onReuse={() => onReuse({ ...song, params: { ...song.params, flash: reusedFlashOptions(song, true) } })} />}
    <FlashArrange song={song} onReuse={onReuse} />
    {result.session_id && duration && <FlashRetake song={song} duration={duration} />}
    {result.session_id && duration && <FlashExtend key={song.id} song={song} duration={duration} />}
  </div>;
}

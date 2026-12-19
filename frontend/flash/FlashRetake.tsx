import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { useGenerationAdmission } from "../react/generation/admission";
import { useI18n } from "../react/i18n";
import { usePlayer } from "../react/player";
import { audioTime } from "../song-result";
import type { Song } from "../types";
import { FlashSectionChoice } from "./FlashSectionChoice";
import { flashText } from "./messages";
import { reusedFlashOptions } from "./options";

function startTime(seconds: number, language: string) {
  const time = audioTime(seconds);
  if (Number.isInteger(seconds)) return time;
  const fraction = (seconds % 1).toLocaleString(language, { maximumFractionDigits: 1 });
  return time + fraction.slice(1);
}

/** Queue another version that keeps the beginning of this recording. */
export function FlashRetake({ song, duration }: { song: Song; duration: number }) {
  const { t, language } = useI18n(), player = usePlayer(), admission = useGenerationAdmission();
  const text = flashText(language);
  const [value, setValue] = useState("");
  const seconds = Number(value);
  const last = (Math.ceil(duration * 10) - 1) / 10;
  const valid = seconds >= 1 && seconds <= last && Number.isInteger(seconds * 10);
  const start = useMutation({
    mutationFn: () => admission.start({
      ...song.params, title: song.title ?? "", folder_id: song.folder_id, group_id: song.group_id, seed: -1, variants: 1,
      instrumental: song.params.instrumental === true || song.lyrics === "[Instrumental]",
      flash: { ...reusedFlashOptions(song), retake: { song_id: song.id, seconds } },
    }),
  });
  return <div className="flash-retake">
    <p className="small">{text.retake_hint}</p>
    <FlashSectionChoice song={song} seconds={seconds} last={last} onChoose={seconds => setValue(seconds.toFixed(1))} />
    <div className="flash-live-actions">
      <label className="field"><span className="lbl">{text.retake_seconds}</span>
        <input type="number" min={1} max={last} step={0.1} placeholder={`1–${last.toLocaleString(language)}`} value={value}
          aria-invalid={value !== "" && !valid} onChange={event => setValue(event.currentTarget.value)} />
      </label>
      {player.song?.id === song.id && <button type="button" className="sek mini"
        onClick={() => setValue((player.engine.current?.getCurrentTime() ?? 0).toFixed(1))}>{text.retake_position}</button>}
      {valid && <span className="flash-time-change">{startTime(seconds, language)} → {audioTime(duration)}</span>}
      <button type="button" className="sek flash-version-start" disabled={!valid || admission.busy || start.isPending} onClick={() => start.mutate()}>{text.retake_start}</button>
    </div>
    {start.data && <p className="small" role="status">{text.retake_queued}</p>}
    {start.error && <p className="setup-error" role="alert">{modelErrorText(start.error, t)}</p>}
  </div>;
}

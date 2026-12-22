import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { useGenerationAdmission } from "../react/generation/admission";
import { describedBy, exceeds, useTextBudget } from "../react/generation/text-budget";
import { SongTextMeter } from "../react/generation/SongTextMeter";
import { useI18n } from "../react/i18n";
import { audioTime } from "../song-result";
import type { Generation, Song } from "../types";
import { extendText } from "./extend-messages";
import { extensionRequest, extensionStart, LONGEST_SECONDS, repeatedExtension, shortestExtension, suggestedLength, sungLyrics } from "./extension";
import { useOrigin } from "./FlashVersion";
import { useFlashContinuation } from "./useFlashContinuation";
import "./extend.css";

/** Queue a version and say what became of it. */
function useVersionStart() {
  const { t, language } = useI18n(), admission = useGenerationAdmission();
  const start = useMutation({ mutationFn: (request: Generation) => admission.start(request) });
  return {
    start: start.mutate, busy: admission.busy || start.isPending,
    note: <>
      {start.data && <p className="small" role="status">{extendText(language).queued}</p>}
      {start.error && <p className="setup-error" role="alert">{modelErrorText(start.error, t)}</p>}
    </>,
  };
}

/** Continue a finished song past its end. Only offered while its engine can do that. */
export function FlashExtend({ song, duration }: { song: Song; duration: number }) {
  const { t, language } = useI18n(), text = extendText(language);
  const { start, busy, note } = useVersionStart();
  const [length, setLength] = useState(String(suggestedLength(duration)));
  const [lyrics, setLyrics] = useState(sungLyrics(song));
  const shortest = shortestExtension(duration), seconds = Number(length);
  const request = extensionRequest(song, duration, seconds, lyrics);
  const budget = useTextBudget(request), tooLong = exceeds(budget?.text);
  const valid = Number.isInteger(seconds) && seconds >= shortest && seconds <= LONGEST_SECONDS;
  return <div className="flash-extend">
    <p className="small">{text.hint(audioTime(extensionStart(duration)))}</p>
    {lyrics !== null && <label className="field"><span className="lbl">{text.lyrics}</span>
      <textarea rows={4} value={lyrics} aria-describedby={describedBy(budget?.text && "extend-text-budget")} onChange={event => setLyrics(event.currentTarget.value)} />
      <span className="small">{text.lyrics_hint}</span>
    </label>}
    {lyrics !== null && <SongTextMeter id="extend-text-budget" budget={budget} announce />}
    <div className="flash-live-actions">
      <label className="field"><span className="lbl">{text.length} ({text.range(shortest, LONGEST_SECONDS)})</span>
        <input type="number" min={shortest} max={LONGEST_SECONDS} step={1} value={length} aria-invalid={!valid}
          onChange={event => setLength(event.currentTarget.value)} />
      </label>
      {valid && <span className="flash-time-change">{audioTime(duration)} → {audioTime(seconds)}</span>}
      <button type="button" className="sek flash-version-start" disabled={!valid || tooLong || busy}
        onClick={() => start(request)}>{text.start}</button>
    </div>
    {tooLong && <p className="setup-error">{t(lyrics === null ? "flash_text_too_long" : "text_budget_shorten_lyrics")}</p>}
    {note}
  </div>;
}

/** Say where an extended version goes on and offer another try while its original can be continued. */
export function FlashExtended({ song }: { song: Song }) {
  const text = extendText(useI18n().language);
  const { start, busy, note } = useVersionStart();
  const retake = song.params.flash?.retake;
  const origin = useOrigin(retake?.extend ? retake.song_id : undefined);
  const { waiting, allowed } = useFlashContinuation(origin.isSuccess ? origin.data : undefined);
  if (!retake?.extend) return null;
  return <div className="flash-extended">
    <span className="small">{text.extended(audioTime(retake.seconds))}</span>
    {(origin.isPending || waiting || allowed?.extend) && <button type="button" className="sek mini" disabled={busy || !allowed?.extend} onClick={() => start(repeatedExtension(song))}>{text.again}</button>}
    {note}
  </div>;
}

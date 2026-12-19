import { useState } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { useGenerationAdmission } from "../react/generation/admission";
import { useI18n } from "../react/i18n";
import { audioTime } from "../song-result";
import type { Generation, Song } from "../types";
import { flashApi } from "./api";
import { extendText } from "./extend-messages";
import { extensionRequest, extensionStart, LONGEST_SECONDS, repeatedExtension, shortestExtension, suggestedLength, sungLyrics } from "./extension";
import { flashOptionsProblem } from "./options";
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
  const extendable = useQuery({
    queryKey: ["flash", "extendable", song.id, song.file], queryFn: () => flashApi.extendable(song.id), staleTime: 0, enabled: shortest <= LONGEST_SECONDS,
  }).data;
  if (!extendable || shortest > LONGEST_SECONDS) return null;
  const problem = flashOptionsProblem({}, song.params.prompt ?? "", song.params.style ?? "", lyrics ?? "");
  const valid = seconds >= shortest && seconds <= LONGEST_SECONDS && !problem;
  return <details className="flash-extend">
    <summary>{text.extend}</summary>
    <p className="small">{text.hint(audioTime(extensionStart(duration)))}</p>
    {lyrics !== null && <label className="field"><span className="lbl">{text.lyrics}</span>
      <textarea rows={6} value={lyrics} onChange={event => setLyrics(event.currentTarget.value)} />
      <span className="small">{text.lyrics_hint}</span>
    </label>}
    <div className="flash-live-actions">
      <label className="field"><span className="lbl">{text.length} ({text.range(shortest, LONGEST_SECONDS)})</span>
        <input type="number" min={shortest} max={LONGEST_SECONDS} step={1} value={length} onChange={event => setLength(event.currentTarget.value)} />
      </label>
      <button type="button" className="sek mini" disabled={!valid || busy} onClick={() => start(extensionRequest(song, duration, seconds, lyrics))}>{text.start}</button>
    </div>
    {problem && <p className="setup-error" role="alert">{t(problem)}</p>}
    {note}
  </details>;
}

/** Say where an extended version goes on and offer another try from the same original. */
export function FlashExtended({ song }: { song: Song }) {
  const text = extendText(useI18n().language);
  const { start, busy, note } = useVersionStart();
  const retake = song.params.flash?.retake;
  if (!retake?.extend) return null;
  return <div className="flash-extended">
    <span className="small">{text.extended(audioTime(retake.seconds))}</span>
    <button type="button" className="sek mini" disabled={busy} onClick={() => start(repeatedExtension(song))}>{text.again}</button>
    {note}
  </div>;
}

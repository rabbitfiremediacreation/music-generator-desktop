import { useQuery } from "@tanstack/react-query";
import { useOrigin } from "../flash/FlashVersion";
import { profileUnavailableText } from "../model-unavailable";
import { modelErrorText } from "../expert-mode";
import { settingsQuery } from "../react/data";
import { useProviderModels } from "../react/generation/provider-models";
import { useI18n } from "../react/i18n";
import { audioTime, songLabel } from "../song-result";
import type { ModelSelection, ReuseSong, Song } from "../types";
import { rerecordText } from "./messages";
import { missingStep, type Readiness } from "./readiness";
import { useWholeScore } from "./score-length";
import { rerecording, scoreTransfer, transferProblem, type Transfer } from "./transfer";
import "./rerecord.css";

/** Where a missing model or engine can be set up. */
export interface SetupRoutes { onModels?: (selection: ModelSelection) => void; onOpenEngines?: () => void }

/** The score a song can pass on to the other model. Nothing while the feature is switched off in Labs. */
export function useTransfer(song: Song): Transfer | undefined {
  const enabled = useQuery(settingsQuery()).data?.labs_rerecord === true;
  return enabled ? scoreTransfer(song) : undefined;
}

function Problem({ transfer }: { transfer: Transfer }) {
  const { language } = useI18n(), text = rerecordText(language);
  const { bytes, seconds, target } = transfer;
  const kib = (value: number) => `${(value / 1024).toLocaleString(language, { maximumFractionDigits: 1 })} KiB`;
  return <p className="setup-error" role="note">{transferProblem(transfer) === "score_too_large"
    ? text.score_too_large(target.name, kib(bytes), kib(target.maxScoreBytes))
    : text.song_too_long(target.name, audioTime(seconds), audioTime(target.maxSeconds))}</p>;
}

function MissingModel({ step, name, onModels, onOpenEngines }: SetupRoutes & { step: Exclude<Readiness, { state: "ready" }>; name: string }) {
  const { t, language } = useI18n(), text = rerecordText(language);
  const bytes = (value: number) => `${(value / 1024 ** 3).toLocaleString(language, { maximumFractionDigits: 1 })} GiB`;
  if (step.state === "unavailable") return <p className="small" role="note">
    {text.unavailable(name)}{step.profile?.unavailable_reason && ` ${profileUnavailableText(step.profile, t, bytes)}`}
  </p>;
  const open = step.state === "engine" ? onOpenEngines : onModels && (() => onModels(step.selection));
  return <>
    <p className="small" role="note">{text.setup(name)}</p>
    {open && <button type="button" className="sek" onClick={open}>{text.setup_action(name)}</button>}
  </>;
}

/** Fill the form for a recording of the same score by the other model. The user starts it there. */
export function Rerecord({ transfer: recorded, onReuse, ...routes }: SetupRoutes & { transfer: Transfer; onReuse: ReuseSong }) {
  const { t, language } = useI18n(), text = rerecordText(language);
  const { provider, name } = recorded.target;
  const transfer = useWholeScore(recorded);
  const settings = useQuery(settingsQuery()).data;
  const { catalog, selection, error } = useProviderModels(provider, true, [], settings);
  return <section className="rerecord" aria-label={text.action(name)}>
    <p className="small">{text.hint(name)}</p>
    {!transfer ? null
      : transferProblem(transfer) ? <Problem transfer={transfer} />
      : selection ? <button type="button" className="sek" onClick={() => onReuse(rerecording(transfer, selection))}>{text.prepare}</button>
      : catalog ? <MissingModel step={missingStep(catalog, provider)} name={name} {...routes} />
      : error && <p className="setup-error" role="alert">{modelErrorText(error, t)}</p>}
  </section>;
}

/** Name the song whose score a recording follows by its current title, also after it was deleted. */
export function ScoreSource({ id }: { id: string }) {
  const text = rerecordText(useI18n().language);
  const origin = useOrigin(id);
  if (origin.isPending) return null;
  return origin.isSuccess ? text.follows(songLabel(origin.data)) : text.follows_deleted;
}

/** Say next to the start button that a song by YuE2 becomes a new recording of a known score. */
export function RerecordNote({ source, score }: { source?: string; score?: string }) {
  const text = rerecordText(useI18n().language);
  if (!source || !score?.trim()) return null;
  return <p className="rerecord-note" role="status"><strong><ScoreSource id={source} /></strong> {text.new_recording}</p>;
}

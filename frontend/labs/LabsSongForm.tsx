import { useMutation } from "@tanstack/react-query";
import { backend } from "../backend";
import { modelErrorText } from "../expert-mode";
import { FlashPlanFields } from "../flash/FlashPlanFields";
import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import type { Generation } from "../types";
import type { LabsEngine, LabsStatus } from "./api";
import { labsText } from "./messages";
import { songLimits, songRequest, type SongDraft } from "./song-draft";

const MAX_SEED = 4_294_967_295;

/** Offers only what the engine supports. The song goes through the normal queue into the library. */
export function LabsSongForm({ engine, status, draft, update, options }: {
  engine: LabsEngine; status: LabsStatus; draft: SongDraft; update: (patch: Partial<SongDraft>) => void;
  /** Settings that only this engine has. */
  options?: Partial<Generation>;
}) {
  const { t, language } = useI18n();
  const text = labsText(engine, language);
  const { minSeconds, automaticPlan } = songLimits[engine];
  const generate = useMutation({ mutationFn: backend.generate, networkMode: "always" });
  return <form className="labs-form" onSubmit={event => {
    event.preventDefault();
    // The settings form is an ancestor in React's tree and must not submit as well.
    event.stopPropagation();
    generate.mutate({ ...songRequest(status, draft), ...options });
  }}>
    <label className="field"><span className="lbl">{text.description}</span>
      <textarea name="prompt" rows={3} required value={draft.prompt} placeholder={text.description_placeholder} onChange={event => update({ prompt: event.currentTarget.value })} />
    </label>
    <Switch name="vocals" label={text.vocals} checked={draft.vocals} onChange={event => update({ vocals: event.currentTarget.checked })} />
    {draft.vocals && <label className="field"><span className="lbl">{text.lyrics}</span>
      <textarea name="lyrics" rows={6} required value={draft.lyrics} onChange={event => update({ lyrics: event.currentTarget.value })} />
    </label>}
    <FlashPlanFields options={draft.plan} update={patch => update({ plan: { ...draft.plan, ...patch } })} instrumental={!draft.vocals} automatic={automaticPlan} />
    <p className="small">{text.plan_hint}</p>
    <div className="inference-grid">
      <label className="field"><span className="lbl">{text.duration(minSeconds, status.max_seconds)}</span>
        <input name="duration" type="number" min={minSeconds} max={status.max_seconds} step={1} required value={draft.duration} onChange={event => update({ duration: event.currentTarget.value })} />
      </label>
      <label className="field"><span className="lbl">{text.seed}</span>
        <input name="seed" type="number" min={0} max={MAX_SEED} step={1} value={draft.seed} onChange={event => update({ seed: event.currentTarget.value })} />
      </label>
    </div>
    <button type="submit" className="aktion" disabled={generate.isPending}>{text.generate}</button>
    {generate.isSuccess && <p role="status">{text.queued}</p>}
    {generate.error && <p className="setup-error" role="alert">{modelErrorText(generate.error, t)}</p>}
  </form>;
}

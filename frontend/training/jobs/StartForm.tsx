import { useQuery } from "@tanstack/react-query";
import { useState, type FormEvent } from "react";
import { queueQuery, settingsQuery } from "../../react/data";
import { useI18n } from "../../react/i18n";
import { ErrorState } from "../../react/ui";
import { jobsApi } from "./api";
import { checkQuery, useJobChange } from "./data";
import { useSizes } from "./format";
import { OptionFields } from "./OptionFields";
import type { Length, Options, Trainer } from "./types";
import { WeightsDownload } from "./WeightsDownload";

/** Choose a model and a length. The raw options only appear in expert mode. */
export function StartForm({ dataset, trainers, clips, heldOut }: { dataset: string; trainers: Trainer[]; clips: number; heldOut: boolean }) {
  const { t, language } = useI18n(), { memory, disk } = useSizes(), number = new Intl.NumberFormat(language);
  const [chosen, setChosen] = useState(trainers[0].id), [length, setLength] = useState<Length>("normal");
  const [own, setOwn] = useState<Partial<Options>>({});
  const expert = useQuery(settingsQuery()).data?.expert_mode ?? false;
  const queue = useQuery(queueQuery()).data;
  const trainer = trainers.find(({ id }) => id === chosen) ?? trainers[0];
  const preset = trainer.lengths.find(item => item.length === length) ?? trainer.lengths[0];
  const options = expert ? { ...preset.options, ...own } : preset.options;
  const check = useQuery(checkQuery(dataset, trainer.id, options));
  const start = useJobChange(() => jobsApi.start(dataset, trainer.id, options));
  const submit = (event: FormEvent) => { event.preventDefault(); start.mutate(); };
  const waits = Boolean(queue?.running.length || queue?.queued);
  const passes = Math.max(1, Math.round(options.steps * options.batch_size / Math.max(1, clips)));
  return <form className="queue-card training-form" onSubmit={submit}>
    <label className="field"><span className="lbl">{t("training_model")}</span>
      <select value={trainer.id} onChange={event => { setChosen(event.currentTarget.value); setOwn({}); }}>
        {trainers.map(({ id, name }) => <option key={id} value={id}>{name}</option>)}
      </select></label>
    {trainer.minimum_memory && <p className="small">{t("training_minimum_memory", memory(trainer.minimum_memory))}</p>}
    <fieldset className="training-lengths">
      <legend className="lbl">{t("training_length")}</legend>
      {trainer.lengths.map(item => <label key={item.length}>
        <input type="radio" name="training-length" checked={item.length === length}
          onChange={() => { setLength(item.length); setOwn({}); }} />
        <span><strong>{t(`training_length_${item.length}`)}</strong>
          <span className="small">{t("training_steps", number.format(item.options.steps))}</span></span>
      </label>)}
    </fieldset>
    <p className="small">{t("training_passes", number.format(passes))}</p>
    {!heldOut && <p className="small">{t("training_nothing_held_out")}</p>}
    {expert && <OptionFields key={`${trainer.id}:${length}`} options={options} onChange={change => setOwn({ ...own, ...change })} />}
    {check.data && <>
      {check.data.problems.length > 0 && <ul className="setup-error" role="alert">
        {check.data.problems.map(problem => <li key={problem}>{t(problem)}</li>)}
      </ul>}
      {check.data.problems.includes("training_weights_missing") && <WeightsDownload key={trainer.id} trainer={trainer.id} bytes={check.data.download_bytes} />}
      {check.data.warnings.map(warning => <p key={warning} className="training-license">{t(warning)}</p>)}
      <p className="small">{t("training_space", disk(check.data.required_bytes), disk(check.data.free_bytes))}</p>
    </>}
    {(check.error ?? start.error) && <ErrorState error={check.error ?? start.error} />}
    <div className="training-actions">
      <button type="submit" className="aktion" disabled={start.isPending || !check.data || check.data.problems.length > 0}>{t("training_begin")}</button>
      {waits && <span className="small">{t("training_waits")}</span>}
    </div>
    <p className="small">{t(trainer.license)}</p>
  </form>;
}

import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { backend } from "../backend";
import { modelErrorText } from "../expert-mode";
import { FlashPlanFields } from "../flash/FlashPlanFields";
import type { FlashOptions } from "../flash/types";
import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import type { Generation } from "../types";
import type { FlashVulkanStatus } from "./api";
import { flashVulkanText } from "./messages";

const MAX_SEED = 4_294_967_295;
const defaultPlan: FlashOptions = { bpm: 120, keyscale: "C major", timesignature: "4" };

/** Offers only what the engine supports. The song goes through the normal queue into the library. */
export function FlashVulkanForm({ status }: { status: FlashVulkanStatus }) {
  const { t, language } = useI18n();
  const text = flashVulkanText(language);
  const [prompt, setPrompt] = useState("");
  const [vocals, setVocals] = useState(false);
  const [lyrics, setLyrics] = useState("");
  const [duration, setDuration] = useState(String(status.max_seconds));
  const [seed, setSeed] = useState("");
  const [plan, setPlan] = useState<FlashOptions>({ ...defaultPlan, language: language === "de" ? "de" : "en" });
  const generate = useMutation({ mutationFn: backend.generate, networkMode: "always" });
  const request = (): Generation => ({
    model_selection: status.selection, prompt, instrumental: !vocals, lyrics: vocals ? lyrics : "",
    duration: Number(duration), seed: seed === "" ? -1 : Number(seed), variants: 1,
    flash: vocals ? plan : { ...plan, language: undefined },
  });
  return <form className="labs-form" onSubmit={event => {
    event.preventDefault();
    // The settings form is an ancestor in React's tree and must not submit as well.
    event.stopPropagation();
    generate.mutate(request());
  }}>
    <label className="field"><span className="lbl">{text.description}</span>
      <textarea name="prompt" rows={3} required value={prompt} placeholder={text.description_placeholder} onChange={event => setPrompt(event.currentTarget.value)} />
    </label>
    <Switch name="vocals" label={text.vocals} checked={vocals} onChange={event => setVocals(event.currentTarget.checked)} />
    {vocals && <label className="field"><span className="lbl">{text.lyrics}</span>
      <textarea name="lyrics" rows={6} required value={lyrics} onChange={event => setLyrics(event.currentTarget.value)} />
    </label>}
    <FlashPlanFields options={plan} update={patch => setPlan(value => ({ ...value, ...patch }))} instrumental={!vocals} automatic={false} />
    <p className="small">{text.plan_hint}</p>
    <div className="inference-grid">
      <label className="field"><span className="lbl">{text.duration(status.max_seconds)}</span>
        <input name="duration" type="number" min={1} max={status.max_seconds} step={1} required value={duration} onChange={event => setDuration(event.currentTarget.value)} />
      </label>
      <label className="field"><span className="lbl">{text.seed}</span>
        <input name="seed" type="number" min={0} max={MAX_SEED} step={1} value={seed} onChange={event => setSeed(event.currentTarget.value)} />
      </label>
    </div>
    <button type="submit" className="aktion" disabled={generate.isPending}>{text.generate}</button>
    {generate.isSuccess && <p role="status">{text.queued}</p>}
    {generate.error && <p className="setup-error" role="alert">{modelErrorText(generate.error, t)}</p>}
  </form>;
}

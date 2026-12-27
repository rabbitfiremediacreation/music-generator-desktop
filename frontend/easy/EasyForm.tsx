import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { bundledProfile, modelErrorText } from "../expert-mode";
import { ACE_STEP_ABILITIES, RANDOM_SEED_VARIANT_LIMIT, boundedDuration, hasGenerationText } from "../generation-limits";
import { policyUnavailableText } from "../model-unavailable";
import { randomPrompt, randomStyle } from "../prompts";
import { generationPolicyQuery } from "../react/data";
import { useGenerationAdmission } from "../react/generation/admission";
import { DEFAULT_PREFERENCES } from "../react/generation/form-state";
import { GenerationPromptField, GenerationStyleField } from "../react/generation/GenerationInputFields";
import { InferenceSlider } from "../react/generation/InferenceSlider";
import { Slider } from "../react/generation/Slider";
import { hasLyricText } from "../react/generation/lyrics-mode";
import { textProblems, useTextBudget } from "../react/generation/text-budget";
import { useI18n } from "../react/i18n";
import type { ModelSelection } from "../types";
import { EasyLyrics } from "./EasyLyrics";
import { easyRequest, sings, type EasyDraft } from "./request";

const emptyDraft: EasyDraft = { prompt: "", style: "", duration: DEFAULT_PREFERENCES.duration, vocals: true, lyrics: "", variants: 1 };

/** The basic song settings and number of variants. Other settings follow the model recommendation. */
export function EasyForm({ selection, ready, blocked }: { selection: ModelSelection; ready: boolean; blocked: boolean }) {
  const { t, language } = useI18n(), admission = useGenerationAdmission();
  const [draft, setDraft] = useState(emptyDraft), [error, setError] = useState<unknown>(null);
  const [generated, setGenerated] = useState(false);
  const policy = useQuery(generationPolicyQuery(selection)).data;
  const abilities = policy?.capabilities ?? bundledProfile(selection)?.capabilities ?? ACE_STEP_ABILITIES;
  const update = (patch: Partial<EasyDraft>) => setDraft(current => ({ ...current, ...patch }));
  const request = easyRequest(draft, { selection, abilities, defaults: policy?.defaults ?? DEFAULT_PREFERENCES, language });
  const budget = useTextBudget(request);
  const problems = budget ? textProblems(budget) : [];
  const vocals = sings(draft, abilities);
  const incomplete = !hasGenerationText(draft.prompt, draft.style) || (vocals && abilities.lyrics_required && !hasLyricText(draft.lyrics));
  const unavailable = ready && policy?.available === false;
  function startNewSong() {
    setDraft(emptyDraft);
    setGenerated(false);
    setError(null);
  }
  async function submit() {
    setError(null);
    try { await admission.start(request); }
    catch (cause) { setError(cause); }
  }
  return <form id="easy-song-form" className="easy-form" onSubmit={event => { event.preventDefault(); void submit(); }}
    onReset={event => { event.preventDefault(); startNewSong(); }}>
    <GenerationPromptField id="easy-prompt" diceId="easy-prompt-dice" label={t("prompt")} hint={t("easy_prompt_hint")} rows={4}
      generated={generated} value={draft.prompt}
      onChange={prompt => { update({ prompt }); setGenerated(false); }}
      onRoll={abilities.sound_effects ? undefined : () => {
        update({ prompt: randomPrompt(!vocals) });
        setGenerated(true);
      }} />
    <GenerationStyleField id="easy-style" diceId="easy-style-dice" chipId="easy-style-chips" label={t("style")}
      hint={t("easy_style_hint")} value={draft.style} onChange={style => update({ style })}
      onRoll={() => update({ style: randomStyle(!vocals) })} />
    <InferenceSlider name="duration" size="XL" format="duration" label={t("length")} defaultValue={DEFAULT_PREFERENCES.duration}
      value={boundedDuration(draft.duration, abilities)} min={abilities.min_duration} max={abilities.max_duration}
      step={abilities.advanced ? 5 : 1} onChange={duration => update({ duration })} />
    <EasyLyrics abilities={abilities} vocals={vocals} lyrics={draft.lyrics} provider={selection.provider} onChange={update} />
    {problems.map(problem => <p key={problem} className="setup-error" role="status">{t(problem)}</p>)}
    {unavailable && <p className="setup-error" role="status">{policyUnavailableText(policy.unavailable_reason, t)}</p>}
    {error !== null && <p className="setup-error" role="alert">{t("error")}: {modelErrorText(error, t)}</p>}
    <div className="field">
      <span className="lbl" title={t("versions_tip")}>{t("versions")}</span>
      <div className="genrow">
        <Slider name="variants" label={t("versions")} title={t("versions_tip")} value={draft.variants}
          min={1} max={RANDOM_SEED_VARIANT_LIMIT} onChange={variants => update({ variants })} />
        <button type="submit" className="aktion big"
          disabled={!ready || !policy || unavailable || incomplete || problems.length > 0 || blocked || admission.busy}>
          {draft.variants > 1 ? t("generate_n", draft.variants) : t("generate")}
        </button>
      </div>
    </div>
  </form>;
}

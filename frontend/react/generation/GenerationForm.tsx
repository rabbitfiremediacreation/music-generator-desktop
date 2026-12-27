import { useCallback, useEffect, useRef, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { randomPrompt, randomStyle } from "../../prompts";
import { bundledProfile, modelErrorText } from "../../expert-mode";
import { ACE_STEP_ABILITIES, DEFAULT_CLIP_BPM, MAX_CLIP_BPM, MAX_EXTENDED_DURATION, RANDOM_SEED_VARIANT_LIMIT, boundedDuration, boundedInferenceValue, clipSeconds, hasGenerationText, supportsExtendedDuration } from "../../generation-limits";
import { profileKey } from "../../creator-models";
import { Switch } from "../../Switch";
import type { Generation, ModelSelection, Yue2Options } from "../../types";
import { reusedYue2Options, Yue2Fields, yue2OptionsError } from "../../yue2/Yue2Fields";
import { yue2ErrorText, yue2Text } from "../../yue2/messages";
import { FlashCreativity } from "../../flash/FlashCreativity";
import { FlashDurationSwitch, FlashFields } from "../../flash/FlashFields";
import { FlashVersionNote } from "../../flash/FlashVersion";
import { RerecordNote } from "../../rerecord/Rerecord";
import { FlashQuality } from "../../flash/FlashQuality";
import { convertSteps } from "../../flash/quality";
import { flashOptionsProblem, flashRequest, reusedFlashOptions } from "../../flash/options";
import { isFlashSong } from "../../flash/profile";
import { policyUnavailableText } from "../../model-unavailable";
import type { FlashOptions, FlashSampler } from "../../flash/types";
import type { ReferenceAudio } from "../audio/useReferenceAudio";
import { healthQuery, queueQuery } from "../data";
import { useI18n } from "../i18n";
import { loraError, loraFamily } from "../models/lora-labels";
import { useGenerationAdmission } from "./admission";
import { analyzedValues, keyscaleForRequest, numericValues, songValues, type FormValues } from "./form-state";
import { useFormValues } from "./useFormValues";
import { useReuseFocus, type ReuseRequest } from "./useReuseFocus";
import { PromptExamples } from "./PromptExamples";
import { SongTextAnnouncement, SongTextMeter } from "./SongTextMeter";
import { DescriptionTokens, describedByTokens } from "./DescriptionTokens";
import { describedBy, nearDescription, nearLyrics, textProblems, useTextBudget } from "./text-budget";
import { useAutoPrompt } from "./useAutoPrompt";
import { usePromptExamples } from "./usePromptExamples";
import { Slider } from "./Slider";
import { InferenceSlider } from "./InferenceSlider";
import { GenerationPromptField, GenerationStyleField, GenerationTitleField } from "./GenerationInputFields";
import { LyricsFields } from "./LyricsFields";
import { SceneMusic } from "./SceneMusic";
import { SceneMusicToggle } from "./SceneMusicToggle";
import { useSceneMusic } from "./useSceneMusic";
import { allowedLyricsModes, isInstrumentalMode, missingCustomLyrics, resolveLyricsMode } from "./lyrics-mode";
import { AdvancedFields } from "./AdvancedFields";
import { ModelInferenceFields } from "./ModelInferenceFields";
import { LoraFields } from "./LoraFields";
import { inferenceOptionKey, inferenceProblem, modelInferenceOptions, restoreModelInference, type ModelInferenceDraft } from "./model-inference";
import { PROMPT_EXAMPLES } from "../../prompt-examples";
import { SHORTEST_UNCUT_SECONDS, soundExamples } from "../../labs/sound-effects";
import { analyzedYue2Style } from "../../style-tags";
import "../../form-preferences-i18n";
import "../../cpu-i18n";

export interface GenerationFormProps {
  selection: ModelSelection | null;
  reference?: ReferenceAudio;
  onSelectionChange?: (selection: ModelSelection) => void;
  settingsBlocked: boolean; modelAllowed?: boolean; folderId?: string | null;
  reuse?: ReuseRequest;
  analysis?: { values: Record<string, unknown>; revision: number; microphone?: boolean };
  recommendedSteps?: { steps: number; revision: number };
  onReady?: () => void;
  onPreferencesFlush?: (flush: () => Promise<void>) => void;
}
/** The steps of a Flash profile belong to the method they were chosen for. */
type ProfileDraft = ModelInferenceDraft & { sampler?: FlashSampler };

export function GenerationForm({ selection, reference, onSelectionChange, settingsBlocked, modelAllowed = true, folderId = null, reuse, analysis, recommendedSteps, onReady, onPreferencesFlush }: GenerationFormProps) {
  const { t, language } = useI18n(), admission = useGenerationAdmission(), client = useQueryClient();
  const { values, setValues, ready, policy, policyUpdatedAt, failed, flush, reset } = useFormValues(selection);
  const [lyricsOpen, setLyricsOpen] = useState<boolean>();
  const [advancedOpen, setAdvancedOpen] = useState(false);
  const [yue2Options, setYue2Options] = useState<Yue2Options>({});
  const [flashOptions, setFlashOptions] = useState<FlashOptions>({});
  const [profileVariants, setProfileVariants] = useState<Record<string, number>>({});
  const [error, setError] = useState<unknown>(null), [queued, setQueued] = useState<number | null>(null);
  const [profileInference, setProfileInference] = useState<Record<string, ProfileDraft>>({});
  const [profileDurations, setProfileDurations] = useState<Record<string, number>>({});
  const [extendedProfile, setExtendedProfile] = useState<string | null>(null);
  const [profileMeters, setProfileMeters] = useState<Record<string, { bars: number; tempo: string }>>({});
  const queue = useQuery({ ...queueQuery(), enabled: queued !== null, staleTime: 0 });
  const abilities = policy?.capabilities ?? bundledProfile(selection)?.capabilities ?? ACE_STEP_ABILITIES;
  const inference = abilities.inference;
  const stepsRange = inference?.steps;
  const yue2 = abilities.yue2_options === true;
  const flash = abilities.flash_options === true;
  const midi = abilities.output_kind === "midi";
  const minimax = selection?.provider === "minimax-music3";
  const fixedProfile = !abilities.advanced || (selection && !selection.language);
  const durationKey = selection ? profileKey(selection) : "";
  const inferenceDraft = profileInference[durationKey] ?? {};
  const extraOptions = inferenceOptionKey(selection);
  const ace = extraOptions === "ace";
  const cfgRange = !abilities.advanced || ace ? inference?.cfg_scale : undefined;
  const cfgDefault = ace && selection?.synthesis.startsWith("acestep-v15-xl-base-") ? 7 : cfgRange?.default;
  const cfgScale = boundedInferenceValue(inferenceDraft.cfg_scale ?? cfgDefault, cfgRange);
  const chosenSteps = inferenceDraft.inference_steps ?? stepsRange?.default;
  const draftSteps = flash && chosenSteps !== undefined ? convertSteps(chosenSteps, inferenceDraft.sampler, flashOptions.sampler) : chosenSteps;
  const inferenceSteps = abilities.advanced ? values.inference_steps : boundedInferenceValue(draftSteps, stepsRange) ?? 0;
  const hasAdvancedFields = abilities.advanced || Boolean(inference) || Boolean(extraOptions) || yue2 || flash;
  const stableAudio = selection?.provider === "stable-audio-3";
  const soundEffects = abilities.sound_effects === true;
  const sfx = selection?.synthesis.startsWith("stable-audio-3-small-sfx") ?? false;
  const modelDuration = sfx ? 8 : stableAudio ? 120 : undefined;
  const canExtend = supportsExtendedDuration(abilities);
  const extendedDuration = canExtend && extendedProfile === durationKey;
  const durationBounds = { min_duration: abilities.min_duration, max_duration: extendedDuration ? MAX_EXTENDED_DURATION : abilities.max_duration };
  const restoreReference = reference?.restore;
  const barOptions = abilities.bars?.length ? abilities.bars : undefined;
  const promptLabel = t(barOptions ? "clip_description" : minimax ? "minimax_music3_prompt" : "prompt");
  const promptHint = t(soundEffects ? "sound_effect_prompt_hint" : midi ? "midi_prompt_hint" : abilities.reference_audio || abilities.style_description ? "prompt_tip" : "prompt_style_combined_hint");
  const meter = profileMeters[durationKey];
  const bars = barOptions?.find(count => count === meter?.bars) ?? barOptions?.[0];
  const tempo = meter?.tempo ?? DEFAULT_CLIP_BPM;
  const clipDuration = bars === undefined ? undefined : clipSeconds(bars, tempo);
  const clipTooLong = clipDuration !== undefined && clipDuration > abilities.max_duration;
  const durationLabel = t(abilities.reference_audio ? "mulacover_maximum_duration" : selection?.provider === "magenta-realtime-2" ? "provider_recording_duration" : selection?.provider === "yue2" ? "provider_duration_limit" : "length");
  const directAce = Boolean(ace && (inferenceDraft.ace?.skip_lm || inferenceDraft.ace?.audio_codes?.trim()));
  const autoLyricsModel = abilities.advanced && !directAce ? selection?.language : undefined;
  const sourceProvider = reuse?.song.params.model_selection?.provider ?? reuse?.song.params.generation_profile?.provider ?? "ace-step";
  const sourceCodes = sourceProvider === "ace-step" ? reuse?.song.result_meta?.audio_codes : undefined;
  const lyricsModes = allowedLyricsModes(abilities, Boolean(autoLyricsModel));
  const lyricsMode = resolveLyricsMode(values.lyricsMode, lyricsModes, abilities.lyrics_required);
  const instrumental = isInstrumentalMode(lyricsMode);
  const duration = clipDuration ?? boundedDuration(fixedProfile || extendedDuration ? profileDurations[durationKey] ?? modelDuration ?? values.duration : values.duration, durationBounds);
  const incompatibleLongAce = ace && duration > abilities.max_duration
    && ((inferenceDraft.ace?.output_format ?? "wav16") !== "wav16" || Boolean(inferenceDraft.ace?.audio_codes?.trim()));
  const inferenceError = incompatibleLongAce
    ? language === "de" ? "Für längere ACE-Step-Songs wähle WAV16 und lasse die Audio-Codes leer." :
      "For longer ACE-Step songs, choose WAV16 and leave audio codes empty."
    : inferenceProblem(selection, inferenceDraft, language, Boolean(reference?.file));
  const seed = values.seed === "" ? -1 : Number(values.seed);
  const randomSeed = seed === -1;
  const selectedVariants = fixedProfile ? profileVariants[durationKey] ?? 1 : values.variants;
  const variants = randomSeed ? Math.min(selectedVariants, RANDOM_SEED_VARIANT_LIMIT) : 1;
  const generateLabel = midi
    ? (variants > 1 ? `${variants}× ${t("midi_generate")}` : t("midi_generate"))
    : (variants > 1 ? t("generate_n", variants) : t("generate"));
  const yue2Problem = yue2 ? yue2OptionsError(yue2Options, instrumental) : undefined;
  const flashProblem = flash ? flashOptionsProblem(flashOptions) : undefined;
  const style = soundEffects ? "" : values.style;
  const hasDescription = hasGenerationText(values.prompt, style);
  const autoPrompt = abilities.prompt && !midi && !barOptions && !minimax && !soundEffects;
  const rolledPrompt = useAutoPrompt(autoPrompt && !hasDescription, instrumental);
  const texts: Generation = {
    model_selection: selection ?? undefined, prompt: rolledPrompt ?? values.prompt, style, instrumental: abilities.instrumental && instrumental,
    ...(!midi && { lyrics: lyricsMode === "custom" ? values.lyrics : "" }),
    ...(flash && { flash: flashRequest(flashOptions, instrumental) }),
    ...(bars !== undefined && { bars, bpm: Number(tempo), cfg_scale: cfgScale, ...modelInferenceOptions(selection, inferenceDraft) }),
  };
  const budget = useTextBudget(texts);
  const descriptionBudget = budget && nearDescription(budget), lyricsBudget = budget && nearLyrics(budget);
  const problems = budget ? textProblems(budget) : [];
  const countsRolledPrompt = Boolean(rolledPrompt && !budget?.text_from_plan && (descriptionBudget?.text || budget?.description));
  const budgetId = describedBy(descriptionBudget?.text && "text-budget", describedByTokens(budget), countsRolledPrompt && "text-budget-rolled");
  const available = policy?.available !== false && (!fixedProfile || Boolean(policy?.capabilities));
  const offersExamples = soundEffects || (autoPrompt && !sfx);
  const scene = useSceneMusic(durationKey,
    abilities.prompt && abilities.instrumental && !midi && !barOptions && !sfx && !abilities.reference_audio);
  const incomplete = (!autoPrompt && !hasDescription) || (barOptions && (clipDuration === undefined || clipTooLong)) ||
    missingCustomLyrics(lyricsMode, values.lyrics) ||
    (abilities.reference_audio && (!reference?.file || !reference.approved || reference.picking));
  useEffect(() => {
    if (queued !== null && queue.isSuccess && !queue.isFetching && queue.data.queued === 0) setQueued(null);
  }, [queued, queue.isSuccess, queue.isFetching, queue.data]);
  const queuedCount = queued === null ? null : queue.data?.queued ?? queued;
  const form = useRef<HTMLFormElement>(null), submitting = useRef(false), hasReady = useRef(false);
  const readyCallback = useRef(onReady); readyCallback.current = onReady;
  const update = useCallback((patch: Partial<FormValues>) => setValues(current => ({ ...current, ...patch })), [setValues]);
  const examples = usePromptExamples(values, update, soundEffects ? soundExamples(t) : PROMPT_EXAMPLES);
  function updateVariants(count: number) {
    if (fixedProfile) setProfileVariants(current => ({ ...current, [durationKey]: count }));
    else update({ variants: count });
  }
  const health = useQuery({ ...healthQuery(client), enabled: false });
  const observed = health.isError ? undefined : health.data?.backend_status;
  const evidence = observed?.state === "running" && observed.synthesis.state === "confirmed" ? observed.synthesis.backend === "cpu" ? "cpu" : ["cuda", "vulkan", "metal"].includes(observed.synthesis.backend) ? "gpu" : undefined : undefined;
  const device = policy?.probed_backend !== undefined && policyUpdatedAt >= health.dataUpdatedAt ? policy.backend : evidence ?? policy?.probed_backend ?? policy?.backend ?? "unknown";
  const risk = abilities.advanced && device !== "gpu" && inferenceSteps >= 30;
  useEffect(() => { if (ready && !hasReady.current) { hasReady.current = true; readyCallback.current?.(); } }, [ready]);
  useEffect(() => { onPreferencesFlush?.(flush); }, [onPreferencesFlush, flush]);
  const reused = useRef<number | null>(null), analyzed = useRef<number | null>(null), recommended = useRef<number | null>(null);
  useEffect(() => {
    if (!reuse || !ready || reused.current === reuse.revision) return;
    reused.current = reuse.revision;
    const savedProfile = reuse.song.params.model_selection;
    if (savedProfile?.provider === "yue2") {
      setYue2Options(reusedYue2Options(reuse.song.params.yue2, reuse.song.result_meta));
    } else setYue2Options(current => current.source_song_id ? {} : current);
    if (isFlashSong(reuse.song)) setFlashOptions(reusedFlashOptions(reuse.song));
    else setFlashOptions(current => current.source_song_id ? {} : current);
    const savedReference = reuse.song.params.reference_audio;
    const savedExtended = Boolean(reuse.song.params.ignore_recommended_duration && savedProfile);
    setExtendedProfile(savedExtended && savedProfile ? profileKey(savedProfile) : null);
    restoreReference?.(savedProfile, savedReference);
    if (savedProfile) onSelectionChange?.(savedProfile);
    const next = songValues(reuse.song, savedProfile ?? selection);
    if (savedProfile) {
      const key = profileKey(savedProfile);
      const draft = restoreModelInference(reuse.song.params, savedProfile);
      setProfileInference(current => ({ ...current, [key]: { ...draft, sampler: reuse.song.params.flash?.sampler } }));
      setProfileVariants(current => ({ ...current, [key]: reuse.song.params.variants ?? 1 }));
    }
    if (savedProfile && (savedExtended || !savedProfile.language || reuse.song.params.bars !== undefined || reuse.song.output_kind === "midi")) {
      const { bars, bpm, duration } = reuse.song.params;
      const key = profileKey(savedProfile);
      if (bars !== undefined && bpm !== undefined) {
        setProfileMeters(current => ({ ...current, [key]: { bars, tempo: String(bpm) } }));
      } else if (duration && reuse.song.output_kind !== "midi") {
        setProfileDurations(current => ({ ...current, [key]: duration }));
      }
      setValues(current => ({ ...next, ...numericValues(current) }));
    } else setValues(next);
    setLyricsOpen(next.lyricsMode !== "instrumental"); setAdvancedOpen(true);
    if (!reuse.focus) form.current?.scrollIntoView?.({ behavior: "smooth", block: "start" });
  }, [reuse, ready, selection, onSelectionChange, setValues, restoreReference]);
  useReuseFocus(form, reuse, ready, selection);
  useEffect(() => {
    if (!analysis || !ready || analyzed.current === analysis.revision) return;
    analyzed.current = analysis.revision;
    if (selection?.provider === "yue2") {
      setValues(current => ({ ...current, style: analyzedYue2Style(current.style, analysis.values) }));
      return;
    }
    if (!abilities.analysis) return;
    setValues(current => analyzedValues(current, analysis.values, Boolean(analysis.microphone)));
    if (String(analysis.values.lyrics || "").replace(/\[[^\]]*\]/g, "").trim()) setLyricsOpen(true);
  }, [abilities.analysis, analysis, ready, selection?.provider, setValues]);
  useEffect(() => {
    if (!recommendedSteps || !ready || recommended.current === recommendedSteps.revision) return;
    recommended.current = recommendedSteps.revision;
    update({ inference_steps: Math.max(1, Math.min(200, recommendedSteps.steps)) });
  }, [recommendedSteps, ready, update]);
  function changeDuration(duration: number) {
    if (fixedProfile || extendedDuration) setProfileDurations(current => ({ ...current, [durationKey]: duration }));
    else update({ duration });
  }
  function changeMeter(bars: number, tempo: string) {
    setProfileMeters(current => ({ ...current, [durationKey]: { bars, tempo } }));
  }
  function changeInference(patch: ProfileDraft) {
    setProfileInference(current => ({ ...current, [durationKey]: { ...current[durationKey], ...patch } }));
  }
  function changeAdvanced(patch: Partial<FormValues>) {
    const { inference_steps, cfg_scale, ...common } = patch;
    if (cfg_scale !== undefined) changeInference({ cfg_scale });
    if (inference_steps !== undefined) {
      if (abilities.advanced) update({ inference_steps });
      else changeInference({ inference_steps, sampler: flashOptions.sampler });
    }
    if (Object.keys(common).length) update(common);
  }
  function startNewSong() {
    setProfileInference(current => ({ ...current, [durationKey]: {} }));
    setProfileVariants(current => ({ ...current, [durationKey]: 1 }));
    setProfileDurations(current => ({ ...current, [durationKey]: modelDuration ?? policy?.defaults.duration ?? 90 }));
    setProfileMeters(current => {
      const next = { ...current };
      delete next[durationKey];
      return next;
    });
    setExtendedProfile(null);
    if (yue2) setYue2Options({});
    if (flash) setFlashOptions({});
    if (!fixedProfile) reset();
    update({
      title: "", prompt: "", style: "", lyrics: "", lyricsMode: undefined, generated: false,
      seed: "", keyscale: "", timesignature: "", vocal_language: "en",
    });
    restoreReference?.();
    setLyricsOpen(undefined);
    setError(null);
  }
  async function submit() {
    if (!ready || !available || incomplete || yue2Problem || flashProblem || problems.length || inferenceError || settingsBlocked || admission.busy || submitting.current) return;
    if (!modelAllowed) { setError(new Error("expert_mode_required")); return; }
    submitting.current = true; setError(null); setQueued(null);
    const request: Generation = {
      ...texts, folder_id: folderId && folderId !== "none" ? folderId : null,
      title: values.title,
      keep_caption: ace ? inferenceDraft.keep_caption ?? true : true, seed, variants,
    };
    if (abilities.reference_audio && reference?.file) request.reference_audio = reference.file.id;
    if (yue2 && Object.values(yue2Options).some(value => value !== undefined)) request.yue2 = yue2Options;
    if (!midi) request.duration = duration;
    if (extendedDuration) request.ignore_recommended_duration = true;
    if (rolledPrompt) update({ prompt: rolledPrompt, generated: true });
    if (bars === undefined && abilities.bpm) request.bpm = values.bpm;
    if (abilities.advanced) Object.assign(request, {
      inference_steps: values.inference_steps, lm_temperature: values.lm_temperature, keyscale: keyscaleForRequest(values.keyscale),
      timesignature: values.timesignature, vocal_language: instrumental ? "" : values.vocal_language,
    });
    if (stepsRange) request.inference_steps = inferenceSteps;
    if (cfgRange && cfgScale !== undefined) request.cfg_scale = cfgScale;
    Object.assign(request, modelInferenceOptions(selection, inferenceDraft));
    try { const result = await admission.start(request, undefined, () => update({ inference_steps: 30 })); if (result) setQueued(result.ids.length); }
    catch (cause) { setError(cause); }
    finally { submitting.current = false; }
  }
  useEffect(() => {
    const hotkey = (event: KeyboardEvent) => {
      if (!event.altKey || event.ctrlKey || event.metaKey || document.querySelector("dialog[open]")) return;
      if (event.code === "KeyG") { event.preventDefault(); if (!settingsBlocked) form.current?.requestSubmit(); }
    };
    document.addEventListener("keydown", hotkey); return () => document.removeEventListener("keydown", hotkey);
  }, [settingsBlocked]);
  const errorText = error instanceof Error ? error.message : String(error);
  const displayedError = errorText.startsWith("mulacover_reference_") ? t(errorText) : errorText.startsWith("yue2_") ? yue2ErrorText(errorText, language) : errorText.startsWith("lora_") ? loraError(new Error(errorText), language) : modelErrorText(error, t);
  const styleLabel = abilities.style_description ? "provider_style_description" : abilities.prompt || abilities.reference_audio ? "style" : "provider_style_tags";
  const styleHint = abilities.style_description ? "provider_style_description_hint" : abilities.reference_audio ? "mulacover_style_hint" : abilities.prompt ? "style_tip" : "provider_style_hint";
  return <form id="genForm" ref={form} onSubmit={event => { event.preventDefault(); void submit(); }}
    onReset={event => { event.preventDefault(); startNewSong(); }}
    onKeyDown={event => { if (event.key === "Enter" && event.target instanceof HTMLInputElement) event.preventDefault(); }} aria-busy={!ready || admission.busy}>
    <fieldset disabled={!ready} className="generation-fields">
      {failed && <p id="genPreferencesError" className="small" role="status">{t("form_preferences_error")}</p>}
      {midi && <h3 className="col-title">{t("midi_mode")}</h3>}
      {minimax && <strong>MiniMax-Music3</strong>}
      <GenerationTitleField id="generation-title" diceId="titleDice" value={values.title} onChange={title => update({ title })} />
      <GenerationPromptField id="generation-prompt" diceId="diceBtn" label={promptLabel}
        title={midi || minimax || barOptions ? undefined : t("prompt_tip")}
        hint={promptHint}
        value={values.prompt} rows={midi || minimax ? 3 : 2}
        placeholder={barOptions ? t("clip_description_example") : minimax ? t("minimax_music3_prompt_placeholder") : midi ? t("midi_prompt_placeholder") : autoPrompt && !hasGenerationText(values.style) ? t("prompt_ph") : undefined}
        generated={values.generated} generatedId="promptGenerated" budgetId={budgetId}
        actions={<>
          {scene.available && <SceneMusicToggle panelId="scene-music" open={scene.open} onToggle={scene.toggle} />}
          {offersExamples && <PromptExamples promptId="generation-prompt" examples={examples} />}
        </>}
        onChange={prompt => update({ prompt, generated: values.generated && prompt === values.prompt })}
        onRoll={soundEffects ? undefined : () => update({ prompt: randomPrompt(instrumental), generated: true })}>
        {scene.open && <SceneMusic id="scene-music" duration={duration} disabled={settingsBlocked || admission.busy}
          onApply={idea => update({
            prompt: idea.prompt, style: idea.style, generated: true,
            lyricsMode: abilities.instrumental_experimental ? "experimental-instrumental" : "instrumental",
            ...(abilities.bpm && { bpm: idea.bpm }),
            ...(abilities.advanced && { timesignature: idea.timesignature }),
          })} />}
      </GenerationPromptField>
      {!soundEffects && <GenerationStyleField id="generation-style" diceId="styleDice" chipId="tagChips"
        label={t(styleLabel)} hint={t(styleHint)} descriptionId={autoPrompt ? "generation-prompt-hint" : undefined} budgetId={budgetId}
        value={values.style} onChange={style => update({ style })}
        onRoll={abilities.reference_audio ? undefined : () => update({ style: randomStyle(instrumental) })} />}
      <div className="text-budget">
        <SongTextMeter id="text-budget" budget={descriptionBudget} />
        <SongTextAnnouncement budget={lyricsBudget} />
        <DescriptionTokens budget={budget} />
        {countsRolledPrompt && <p id="text-budget-rolled" className="small">{t("text_budget_rolled")}</p>}
      </div>
      {barOptions && bars !== undefined ? <>
        <div className="clip-meter">
          <label className="field">
            <span className="lbl">{t("clip_bars")}</span>
            <select name="bars" value={bars} onChange={event => changeMeter(Number(event.target.value), tempo)}>
              {barOptions.map(count => <option key={count}>{count}</option>)}
            </select>
          </label>
          <InferenceSlider name="bpm" label="BPM" min={1} max={MAX_CLIP_BPM} defaultValue={Number(DEFAULT_CLIP_BPM)}
            value={Number(tempo)} onChange={bpm => changeMeter(bars, String(bpm))} />
        </div>
        <output className="small" aria-live="polite">
          {clipDuration !== undefined && t("clip_length", clipDuration.toLocaleString(language, { maximumFractionDigits: 3 }))}
          {clipTooLong && <span className="setup-error"> {t("clip_too_long", abilities.max_duration)}</span>}
        </output>
      </> : !midi && <>
        <div className="field">
          {abilities.min_duration === abilities.max_duration
            ? <><span className="lbl">{durationLabel}</span><span>{t("provider_duration_hint", duration, duration)}</span></>
            : <InferenceSlider name="duration" size="XL" defaultValue={90} label={durationLabel} title={extendedDuration ? t("provider_duration_hint", durationBounds.min_duration, durationBounds.max_duration) : minimax ? t("minimax_music3_duration_hint") : abilities.advanced ? t("length_tip") : t("provider_duration_hint", abilities.min_duration, abilities.max_duration)} value={duration} min={durationBounds.min_duration} max={durationBounds.max_duration} step={abilities.advanced ? 5 : 1} format="duration" onChange={changeDuration} />}
          {soundEffects && duration < SHORTEST_UNCUT_SECONDS && <span className="small" aria-live="polite">{t("sound_effect_cut_hint")}</span>}
          {canExtend && <Switch className="duration-override" label={t("ignore_recommended_duration")} checked={extendedDuration}
            aria-describedby={extendedDuration ? "extended-duration-hint" : undefined}
            onChange={event => setExtendedProfile(event.target.checked ? durationKey : null)} />}
          {flash && <FlashDurationSwitch options={flashOptions} onChange={setFlashOptions} />}
          {extendedDuration && <span className="small" id="extended-duration-hint">{t("extended_duration_hint")}</span>}
          {duration > 300 && <span className="small" id="lenHint" aria-live="polite">{t("len_long")}</span>}
        </div>
        {flash && <>
          <FlashQuality steps={inferenceSteps} sampler={flashOptions.sampler} onChange={inference_steps => changeAdvanced({ inference_steps })} />
          <FlashCreativity options={flashOptions} update={patch => setFlashOptions(current => ({ ...current, ...patch }))} />
        </>}
        {abilities.bpm && <div className="field"><span className="lbl" title={t("bpm_tip")}>BPM</span><Slider name="bpm" label="BPM" value={values.bpm} min={50} max={200} format="bpm" onChange={bpm => update({ bpm })} /></div>}
      </>}
      {lyricsModes.length > 0 && <LyricsFields values={values} update={update} mode={lyricsMode} modes={lyricsModes}
        provider={selection?.provider} autoModel={autoLyricsModel} vocalLanguage={abilities.advanced}
        open={lyricsOpen ?? abilities.lyrics_required} setOpen={setLyricsOpen} budget={lyricsBudget} />}
      {hasAdvancedFields && <AdvancedFields values={{ ...values, inference_steps: inferenceSteps, cfg_scale: cfgScale }}
        update={changeAdvanced} risk={risk} open={advancedOpen} setOpen={setAdvancedOpen}
        steps={inferenceDraft.ace?.custom_timesteps ? undefined : abilities.advanced || stepsRange} cfg={cfgRange} extras={abilities.advanced}
        ace={ace ? { selection, draft: inferenceDraft, update: changeInference, reuseCodes: typeof sourceCodes === "string" ? sourceCodes : undefined } : undefined}>
        {!ace && <ModelInferenceFields selection={selection} draft={inferenceDraft} negativeBudget={budget?.negative_prompt} update={changeInference} />}
        {(extraOptions === "musicgen" || selection?.provider === "diffrhythm2" || flash ||
          ((extraOptions === "stable_audio" || extraOptions === "heartmula" || extraOptions === "minimax") &&
            loraFamily(undefined, selection))) &&
          <LoraFields selection={selection} value={inferenceDraft.lora} onChange={lora => changeInference({ lora })} />}
        {yue2 && <>
          <LoraFields selection={selection} value={inferenceDraft.lora} onChange={lora => changeInference({ lora })}
            nar={inferenceDraft.yue2_nar_lora} onNarChange={yue2_nar_lora => changeInference({ yue2_nar_lora })} />
          <Yue2Fields embedded options={yue2Options} onChange={setYue2Options} language={language} />
        </>}
        {flash && <FlashFields options={flashOptions} onChange={setFlashOptions} instrumental={instrumental} planBudget={budget?.plan_caption} />}
      </AdvancedFields>}
      {!abilities.advanced && <label className="field"><span className="lbl">{yue2 ? yue2Text(language).acousticSeed : "Seed"}</span><input name="seed" type="number" min={-1} max={abilities.max_seed ?? Number.MAX_SAFE_INTEGER} placeholder={t("seed_ph")} value={values.seed} onChange={event => update({ seed: event.target.value })} /></label>}
      <div className="genbar">
        {flash && <FlashVersionNote options={flashOptions} />}
        {yue2 && <RerecordNote source={yue2Options.source_song_id} score={yue2Options.abc} />}
        {risk && <p id="cpuGenerationWarning" className="cpu-warning" role="status" aria-live="polite">{t(device === "cpu" ? "cpu_warning" : "cpu_unknown_warning")}</p>}
        {ready && !available && <p className="setup-error" role="status">{policyUnavailableText(policy?.unavailable_reason, t)}</p>}
        {yue2Problem && <p className="setup-error" role="status">{yue2ErrorText(yue2Problem, language)}</p>}
        {flashProblem && <p className="setup-error" role="status">{t(flashProblem)}</p>}
        {problems.filter(problem => problem !== flashProblem).map(problem => <p key={problem} className="setup-error">{t(problem)}</p>)}
        {inferenceError && <p className="setup-error" role="alert">{inferenceError}</p>}
        <div className="field">
          {randomSeed && <span className="lbl" title={t("versions_tip")}>{t("versions")}</span>}
          <div className="genrow">
            {randomSeed && <Slider name="variants" label={t("versions")} title={t("versions_tip")} value={variants} min={1}
              max={RANDOM_SEED_VARIANT_LIMIT} onChange={updateVariants} />}
            <button type="submit" id="genBtn" className="aktion big" disabled={!ready || !available || incomplete || Boolean(yue2Problem || flashProblem || inferenceError) || problems.length > 0 || admission.busy || settingsBlocked || !modelAllowed}>{generateLabel}</button>
          </div>
        </div>
        {error !== null && <p className="setup-error" role="alert">{t("error")}: {displayedError}</p>}{queuedCount !== null && queuedCount > 0 && <p role="status" aria-live="polite">{t("an_queued", queuedCount)}</p>}
      </div>
    </fieldset>
  </form>;
}

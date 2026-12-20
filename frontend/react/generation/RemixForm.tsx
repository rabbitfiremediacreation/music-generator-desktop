import { useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { audioPermissionPrompt, confirmAudioPermission } from "../../audio-permission";
import { backend } from "../../backend";
import { modelErrorText } from "../../expert-mode";
import { hasGenerationText } from "../../generation-limits";
import { randomPrompt, randomStyle } from "../../prompts";
import { audioTime } from "../../song-result";
import type { ModelSelection, RemixMode, RemixOrigin, Song } from "../../types";
import { generationPolicyQuery } from "../data";
import { useI18n } from "../i18n";
import { loraError } from "../models/lora-labels";
import { useGenerationAdmission } from "./admission";
import { DEFAULT_PREFERENCES } from "./form-state";
import { GenerationPromptField, GenerationStyleField, GenerationTitleField } from "./GenerationInputFields";
import { LyricsFields, type LyricValues } from "./LyricsFields";
import { hasLyricText, missingCustomLyrics, type LyricsMode } from "./lyrics-mode";
import { InferenceSlider } from "./InferenceSlider";
import { AceInferenceFields } from "./AceInferenceFields";
import { defaultAceTrack, inferenceProblem, isBaseAce, modelInferenceOptions, restoreModelInference, type ModelInferenceDraft } from "./model-inference";
import { profileKey } from "../../creator-models";
import { extensionContext, extensionSettings, extensionSourceDuration, extensionTitle, initialExtension } from "./song-extension";
import { SongExtensionFields } from "./SongExtensionFields";

type Source = { name: string; song?: Song; songId?: string; reference?: string; origin?: RemixOrigin };
const REMIX_LYRICS_MODES = ["custom", "instrumental"] as const;

function remixLyrics(song?: Song): LyricValues {
  const generated = song?.result_meta?.lyrics;
  const supplied = song?.params.lyrics?.trim() ? song.params.lyrics : song?.lyrics;
  const lyrics = supplied?.trim() ? supplied : typeof generated === "string" ? generated : "";
  const custom = song?.params.instrumental !== true && hasLyricText(lyrics);
  return {
    lyrics: custom ? lyrics : "",
    lyricsMode: custom ? "custom" : "instrumental",
    vocal_language: song?.params.vocal_language ?? "",
  };
}

export function RemixForm({ song, reuse, extend, selection, folder, blocked }: {
  song?: Song; reuse?: Song; extend?: boolean; selection?: ModelSelection; folder: string; blocked: boolean;
}) {
  const { t, language } = useI18n();
  const admission = useGenerationAdmission();
  const saved = reuse?.params;
  const savedMode = saved?.remix?.mode ?? (extend ? "extend" : "cover");
  const savedSelection = saved?.model_selection;
  const [source, setSource] = useState<Source | undefined>(() => {
    if (song) return { name: song.title || song.caption, song };
    const songId = saved?.remix?.source_song_id;
    const reference = saved?.reference_audio;
    if (reference || songId) return { name: t("mulacover_previous_reference"), songId, reference, origin: saved?.remix?.origin };
  });
  const duration = extensionSourceDuration(song, reuse);
  const [extensionDraft, setExtensionDraft] = useState(() => initialExtension(duration, reuse));
  const extension = extensionSettings(extensionDraft, duration);
  const [customTitle, setTitle] = useState<string | null>(null);
  const text = saved ?? (extend ? song?.params : undefined);
  const [prompt, setPrompt] = useState(() => extend && !hasGenerationText(text?.prompt ?? "", text?.style ?? "")
    ? song?.caption ?? "" : text?.prompt ?? "");
  const [style, setStyle] = useState(text?.style ?? "");
  const [generated, setGenerated] = useState(false);
  const [vocal, setVocal] = useState(() => remixLyrics(reuse ?? song));
  const [lyricsOpen, setLyricsOpen] = useState(() => vocal.lyricsMode === "custom");
  const [requestedMode, setMode] = useState<RemixMode>(savedMode);
  const [steps, setSteps] = useState(saved?.inference_steps || DEFAULT_PREFERENCES.inference_steps);
  const [options, setOptions] = useState<Record<string, ModelInferenceDraft>>(() => saved && savedSelection
    ? { [profileKey(savedSelection) + savedMode]: restoreModelInference(saved, savedSelection) } : {});
  const [seed, setSeed] = useState(() => String(saved?.seed ?? reuse?.seed ?? ""));
  const [picking, setPicking] = useState(false);
  const pickingFile = useRef(false);
  const [dragging, setDragging] = useState(false);
  const [queued, setQueued] = useState(false);
  const [error, setError] = useState("");
  const policy = useQuery({ ...generationPolicyQuery(selection ?? null), enabled: !blocked && !!selection, retry: false, networkMode: "always" });
  const busy = blocked || picking || admission.busy;
  const modelReady = policy.isSuccess && policy.data.available !== false;
  const lyricsMode: LyricsMode = vocal.lyricsMode ?? "instrumental";
  const instrumental = lyricsMode === "instrumental";
  const base = isBaseAce(selection);
  const mode = !base && (requestedMode === "extract" || requestedMode === "complete") ? "cover" : requestedMode;
  const extending = mode === "extend";
  const defaultTitle = extending && source ? extensionTitle(source.name, extension.seconds, reuse)
    : reuse?.title ?? (source ? `${source.name} (Remix)` : "");
  const title = customTitle ?? defaultTitle;
  const trackMode = mode === "extract" || mode === "complete" ? mode : undefined;
  const complete = Boolean(source && selection && modelReady && (trackMode || hasGenerationText(prompt, style)))
    && !missingCustomLyrics(lyricsMode, vocal.lyrics);
  const cpuRisk = Boolean(policy.data && policy.data.backend !== "gpu" && steps >= 30);
  const key = selection ? profileKey(selection) + mode : "";
  const draft = options[key] ?? {};
  const rangeEnd = draft.ace?.repainting_end ?? -1;
  const invalidRange = mode === "repaint" && rangeEnd !== -1 && (rangeEnd < 0 || rangeEnd <= (draft.ace?.repainting_start ?? 0));
  const problem = invalidRange ? (language === "de" ? "Wähle ein Bereichsende nach dem Anfang oder −1 für Auto." :
    "Choose a range end after the start, or −1 for Auto.") : inferenceProblem(selection, draft, language, Boolean(source), mode);
  function changeOptions(patch: ModelInferenceDraft) {
    setOptions(current => ({ ...current, [key]: { ...current[key], ...patch } }));
  }

  async function pick(dropped?: File) {
    if (busy || pickingFile.current) return;
    pickingFile.current = true;
    setPicking(true);
    setError("");
    try {
      const permission = audioPermissionPrompt("remix");
      if (dropped && !await confirmAudioPermission(dropped.name, permission)) return;
      const file = dropped
        ? await backend.uploadRemixReference(dropped)
        : await backend.pickReferenceAudio(t("remix_source"), permission);
      if (!file) return;
      const next = { name: file.name, reference: file.id };
      if (!title) setTitle(null);
      setSource(next);
      setVocal(remixLyrics());
      setLyricsOpen(false);
      setQueued(false);
    } catch (cause) {
      setError(modelErrorText(cause, t));
    } finally {
      pickingFile.current = false;
      setPicking(false);
    }
  }

  async function submit() {
    if (!source || !selection || busy || !complete || problem) return;
    const sourceSong = source.song ?? reuse;
    setError("");
    setQueued(false);
    try {
      const result = await admission.start({
        model_selection: selection,
        remix: { mode, source_song_id: source.song?.id ?? source.songId, origin: source.origin, ...(extending ? { extension } : {}) },
        reference_audio: source.reference,
        title: title.trim() || defaultTitle,
        ...(extending && sourceSong ? extensionContext(sourceSong) : {}),
        prompt, style, lyrics: instrumental ? "" : vocal.lyrics, instrumental,
        caption: trackMode ? saved?.caption || source.song?.caption || draft.ace?.track || defaultAceTrack(trackMode) : undefined,
        vocal_language: instrumental ? "" : vocal.vocal_language,
        inference_steps: steps, seed: seed === "" ? -1 : Number(seed),
        ...modelInferenceOptions(selection, draft, mode),
        ...(draft.cfg_scale !== undefined ? { cfg_scale: draft.cfg_scale } : {}),
        folder_id: sourceSong ? sourceSong.folder_id : folder && folder !== "none" ? folder : null,
      }, undefined, () => setSteps(30));
      if (result) setQueued(true);
    } catch (cause) {
      setError(cause instanceof Error && cause.message.startsWith("lora_") ? loraError(cause, language) : modelErrorText(cause, t));
    }
  }

  return <form id="remixForm" onSubmit={event => { event.preventDefault(); void submit(); }}
    onKeyDown={event => { if (event.key === "Enter" && event.target instanceof HTMLInputElement) event.preventDefault(); }}
    aria-busy={picking || admission.busy}>
    <fieldset disabled={busy} className="generation-fields">
      <div className="field">
        <span className="lbl" id="remix-source-label">{t("remix_source_label")}</span>
        {extending ? <div className="remix-source" role="group" aria-labelledby="remix-source-label">
          <strong>{source?.name}{source?.song?.letter && ` ${source.song.letter}`}</strong>
          {duration !== null && <span className="small">{t("extend_total", audioTime(duration + extension.seconds))}</span>}
          <span className="small">{t("extend_hint")}</span>
        </div> : <div className="remix-source" role="group" aria-labelledby="remix-source-label" data-dragging={dragging || undefined}
          onDragOver={event => { event.preventDefault(); if (!busy) setDragging(true); }}
          onDragLeave={() => setDragging(false)}
          onDrop={event => {
            event.preventDefault();
            setDragging(false);
            const dropped = event.dataTransfer.files[0];
            if (dropped) void pick(dropped);
          }}>
          <button type="button" className="sek" onClick={() => void pick()}>{t("remix_source")}</button>
          {source && <strong>{source.name}</strong>}
          <span className="small">{t("remix_pick_hint")}</span>
        </div>}
      </div>
      {extending && <SongExtensionFields song={source?.song} duration={duration} extension={extension}
        update={patch => setExtensionDraft(current => ({ ...current, ...patch }))} />}
      <GenerationTitleField id="remix-title" diceId="remix-title-dice" value={title} onChange={setTitle} />
      <GenerationPromptField id="remix-prompt" diceId="remix-prompt-dice" label={t("remix_prompt")}
        hint={t("prompt_style_combined_hint")} value={prompt} rows={2}
        generated={generated} onChange={next => { setPrompt(next); setGenerated(false); }}
        onRoll={() => { setPrompt(randomPrompt(instrumental)); setGenerated(true); }} />
      <GenerationStyleField id="remix-style" diceId="remix-style-dice" chipId="remix-tag-chips" label={t("style")}
        hint={t("style_tip")} descriptionId="remix-prompt-hint" value={style} onChange={setStyle}
        onRoll={() => setStyle(randomStyle(instrumental))} />
      <label className="field"><span className="lbl">{t("remix_mode")}</span>
        <select value={mode} onChange={event => setMode(event.currentTarget.value as RemixMode)}>
          <option value="cover">{t("remix_cover")}</option>
          <option value="cover-nofsq">{t("remix_close")}</option>
          <option value="repaint">{language === "de" ? "Bereich neu erzeugen oder verlängern" : "Regenerate or extend a region"}</option>
          {savedMode === "extend" && (source?.song || source?.songId) && <option value="extend">{t("extend_song")}</option>}
          {base && <>
            <option value="extract">{language === "de" ? "Spur isolieren (ACE-Step)" : "Isolate track (ACE-Step)"}</option>
            <option value="complete">{language === "de" ? "Mix aus einer Spur vervollständigen" : "Complete a mix from a track"}</option>
          </>}
        </select>
      </label>
      <LyricsFields values={vocal} update={patch => setVocal(current => ({ ...current, ...patch }))}
        mode={lyricsMode} modes={REMIX_LYRICS_MODES} provider="ace-step" vocalLanguage
        open={lyricsOpen} setOpen={setLyricsOpen} idPrefix="remix-" />
      <details className="generation-advanced">
        <summary>{t("advanced")}</summary>
        <div className="generation-advanced-body">
          <AceInferenceFields selection={selection} draft={draft} mode={mode} update={changeOptions}>
            {!draft.ace?.custom_timesteps && <InferenceSlider name="inference_steps" label={t("iterations")} title={t("iterations_tip")}
              value={steps} defaultValue={DEFAULT_PREFERENCES.inference_steps} min={1} max={200} risk={cpuRisk} onChange={setSteps} />}
            {selection && <InferenceSlider name="cfg_scale" label={t("cfg_scale")} size="S" value={draft.cfg_scale} defaultValue={1}
              min={0} max={20} step={0.1} onChange={cfg_scale => changeOptions({ cfg_scale })} />}
          </AceInferenceFields>
          <label className="field"><span className="lbl" title={t("seed_tip")}>Seed</span>
            <input name="seed" type="number" min={-1} max={Number.MAX_SAFE_INTEGER} value={seed}
              placeholder={t("seed_ph")} onChange={event => setSeed(event.target.value)} />
          </label>
        </div>
      </details>
      <div className="genbar">
        {selection && policy.isError && <p className="setup-error" role="alert">{modelErrorText(policy.error, t)}</p>}
        {policy.data?.available === false && <p className="setup-error" role="status">{t(policy.data.unavailable_reason || "provider_unavailable")}</p>}
        <div className="genrow">
          <button type="submit" className="aktion big" disabled={busy || !complete || Boolean(problem)}>{t(extending ? "extend_song" : "remix_submit")}</button>
        </div>
        {error && <p className="setup-error" role="alert">{t("error")} {error}</p>}
        {problem && <p className="setup-error" role="alert">{problem}</p>}
        {queued && <p role="status" aria-live="polite">{t("remix_queued")}</p>}
      </div>
    </fieldset>
  </form>;
}

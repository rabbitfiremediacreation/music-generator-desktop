import { mockConvertFileSrc, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import catalog from "../models/catalog.json";
import { bundledProfile } from "./expert-mode";
import { ACE_STEP_ABILITIES } from "./generation-limits";
import { setupFixture, standard } from "./react/setup/fixtures";
import { previewLoraSuggestions } from "./browser-preview-loras";
import { previewFlashImport, previewFlashLoras, previewFlashStatus, previewFlashTerms } from "./browser-preview-flash";
import { previewChordSheet, previewContinuation, previewFlashSongs, previewLeadSheet, previewMaster, previewParts, previewScore, previewSections, previewTreatment } from "./browser-preview-songs";
import { previewAudio, previewPassage } from "./browser-preview-audio";
import { previewEffects } from "./browser-preview-effects";
import { previewTraining } from "./browser-preview-training";
import { previewTrainingQueue } from "./browser-preview-training-jobs";
import type { Job } from "./training/jobs/types";
import { songDuration } from "./song-result";
import { isMastering } from "./mastering/song";
import { canMaster } from "./mastering/song";
import type { MasterEffect } from "./mastering/effect/types";
import type { MasterCurve, MasterOptions } from "./mastering/types";
import type { Filter, GenerationFormPreferences, GenerationPolicy, LoraAdapter, HuggingFaceCandidate, HuggingFacePin, ModelAbilities, ModelTarget, ModelSelection, Settings, SettingsPatch, Song } from "./types";

export function installBrowserPreview() {
  const hardware = { ...setupFixture.hardware, ram_bytes: 128 * 1024 ** 3, gpu: "Metal", cpu_only: false };
  const profiles = catalog.profiles.map(profile => ({ ...profile, ...(profile.capabilities.flash_options
    ? { available: false, engine_installed: !profile.capabilities.flash_service, unavailable_reason: "flash_consent_required" }
    : { available: true, engine_installed: true }) }));
  const recommendations = catalog.basic_models.synthesis.map(synthesis => ({ ...standard, synthesis }));
  const easyExamples = profiles.filter(profile => ["ace-music-flash-native-4bit", "yue2/YuE2-3B-Q8_0.gguf", "mrt2_small"].includes(profile.selection.synthesis)).map(profile => profile.selection);
  const [, owner, repository, , revision] = new URL(catalog.base_url).pathname.split("/");
  const discovery = catalog.models.flatMap((model): HuggingFaceCandidate[] => {
    const legacy = model.provider === "ace-step" && (model.role === "synthesis" || model.role === "language");
    const source = legacy ? { repository: `${owner}/${repository}`, revision, path: model.file } : model.source;
    const profile = legacy ? standard : catalog.profiles.find(item => item.files.includes(model.file))?.selection;
    if (!source || !profile || (!legacy && (model.role !== "weights" ||
      !["Serveurperso/YuE2-GGUF", "audio-cpp/audio.cpp-gguf", "themindstudio/HeartMuLa-GGUF"].includes(source.repository)))) return [];
    return [{
      pin: { source, bytes: model.estimated_bytes, sha256: model.sha256 },
      selection: profile, provider: model.provider, role: model.role, family: model.family, precision: model.precision,
    }];
  });
  let needsSetup = new URLSearchParams(location.search).has("setup");
  let settings: Settings = { ...setupFixture.settings, setup_complete: true, expert_mode: true, flash_dit_precision: "BF16", flash_low_vram: false, mp3_available: true, recommended_profiles: recommendations };
  let huggingFaceTokenConfigured = false;
  let preferences: GenerationFormPreferences = { duration: 90, bpm: 0, inference_steps: 30, lm_temperature: 1.2, variants: 2 };
  let selection = standard;
  let curves: MasterCurve[] = [{ id: "demo-curve", name: "Trip-Hop" }];
  let loras = [...previewFlashLoras];
  const removedModels = new Set<string>();
  const missing: Song[] = [
    { id: "preview-1", title: "Night Train", caption: "A mellow jazz trio with brushed drums", favorite: true },
    { id: "preview-2", title: "First Light", caption: "Ambient synths and soft piano", favorite: false },
  ].map(song => ({
    ...song, group_id: song.id, letter: "A", created_at: "2026-11-01T10:00:00Z",
    finished_at: "2026-11-01T10:01:00Z", status: "done", message: null, lyrics: "[Instrumental]",
    seed: 42, params: { prompt: song.caption, duration: 30, model_selection: standard },
    result_meta: null, file: null, audio_missing: true, folder_id: null, path: null,
  }));
  const songs = [...previewFlashSongs, ...missing];
  /** Mirror the Labs switch that widens the sound effects model. */
  function offered(selection: ModelSelection, capabilities: ModelAbilities): ModelAbilities {
    return settings.labs_sound_effects && selection.synthesis.startsWith("stable-audio-3-small-sfx")
      ? { ...capabilities, min_duration: 1, max_duration: 60, sound_effects: true } : capabilities;
  }

  function getSong(id: unknown) {
    const song = songs.find(item => item.id === id);
    if (!song) throw new Error("Song not found");
    return song;
  }

  function getDeletable(id: unknown) {
    const song = getSong(id);
    if (song.renditions?.some(item => item.status === "running") || isMastering(song)) throw new Error("Cancel the song before deleting it");
    return song;
  }

  function replaceSong(song: Song) {
    songs[songs.findIndex(item => item.id === song.id)] = song;
    return song;
  }

  function listSongs(filter: Filter = {}) {
    const query = filter.q?.trim().toLowerCase();
    return songs.filter(song =>
      (!query || `${song.title} ${song.caption}`.toLowerCase().includes(query)) &&
      (!filter.favorites || song.favorite) &&
      (!filter.recorded || canMaster(song)) &&
      (!filter.group || song.group_id === filter.group) &&
      (!filter.folder || filter.folder === "none" || song.folder_id === filter.folder));
  }

  mockWindows("main");
  mockConvertFileSrc("macos");
  playBlobs();
  const keepLora = (adapter: LoraAdapter) => {
    const existing = loras.find(item => item.id === adapter.id);
    if (!existing) loras = [...loras, adapter];
    return existing ?? adapter;
  };
  const training = previewTraining(id => getSong(id), keepLora), effects = previewEffects();
  let masterEffect: MasterEffect | undefined;
  mockIPC((command, payload) => {
    const args = (payload ?? {}) as Record<string, unknown>;
    if (command in training) return training[command](args);
    if (command in effects) return effects[command](args);
    switch (command) {
      case "startup_status": return { attempt: 1 };
      case "startup_allowed": return true;
      case "startup_show_main":
      case "startup_complete":
      case "configure_app_menu":
        return undefined;
      case "bootstrap": return { ...setupFixture, needs_setup: needsSetup, hardware, settings, recommended_profiles: [...recommendations, ...easyExamples] };
      case "setup_estimate": return { missing_bytes: 0, free_bytes: 1024 ** 4 };
      case "setup_library":
        needsSetup = false;
        return { ok: true, mode: "single", backend_status: null };
      case "get_settings": return settings;
      case "save_settings":
        settings = { ...settings, ...(args.values as SettingsPatch) };
        return settings;
      case "problem_report": return "- **App:** Browser preview\n- **System:** no desktop app";
      case "get_generation_form_preferences": return preferences;
      case "save_generation_form_preferences":
        preferences = args.values as GenerationFormPreferences;
        return undefined;
      case "generation_policy": {
        const profile = bundledProfile((args.selection as ModelSelection | null) ?? selection);
        return {
          backend: "gpu", detected_backend: "metal", cpu_iteration_behavior: settings.cpu_iteration_behavior,
          recommended_steps: 30, defaults: preferences, available: !profile?.capabilities.flash_options,
          unavailable_reason: profile?.capabilities.flash_options ? "flash_consent_required" : undefined,
          capabilities: profile ? offered(profile.selection, profile.capabilities) : ACE_STEP_ABILITIES,
        } satisfies GenerationPolicy;
      }
      case "health": {
        const component = { state: "not_started", backend: "unknown", device: null, reason: null };
        return { ok: true, backend_status: { state: "not_started", synthesis: component, language_model: component } };
      }
      case "list_songs": return listSongs(args.filter as Filter);
      case "list_song_page": {
        const matching = listSongs(args.filter as Filter);
        const offset = Number(args.offset);
        return { songs: matching.slice(offset, offset + Number(args.limit)), total: matching.length };
      }
      case "get_song": return getSong(args.id);
      case "delete_song":
        songs.splice(songs.indexOf(getDeletable(args.id)), 1);
        return undefined;
      case "read_song_audio": return previewAudio(songDuration(getSong(args.id)) ?? 0);
      case "export_file": return false;
      case "list_folders": return { folders: [], all: songs.length, none: songs.length };
      case "queue": {
        const rendering = songs.find(song => song.renditions?.some(item => item.status === "running"));
        const trained = previewTrainingQueue(training.training_jobs({ dataset: "demo-ready" }) as Job[], songs.length, "Harbour tapes");
        if (trained) return trained;
        const running = rendering ? [{ id: "demo-ultra", caption: rendering.title, message: null, kind: "quality" }] : [];
        const progress = rendering ? { job_id: "demo-ultra", phase: "generation", sequence: 1, elapsed_seconds: 45,
          step: 42, total_steps: 100, overall_percent: 42, estimated_remaining_seconds: 62 } : null;
        return { running, queued: 0, active: Boolean(rendering), progress, library: { count: songs.length, bytes: 0 } };
      }
      case "engine_package_status":
        return [{ id: "ace-step", bytes: 0, installed: true, update_available: false, install_command: null }];
      case "flash_live": return null;
      case "flash_sections": return previewSections(String(args.id));
      case "flash_chord_sheet": return previewChordSheet(String(args.id));
      case "flash_lead_sheet": return previewLeadSheet(String(args.id));
      case "flash_score_parts": return previewParts(String(args.id));
      case "flash_arrange_score": return previewScore(String(args.id), args.order as number[]);
      case "flash_continuation": return previewContinuation(getSong(args.id));
      case "flash_select_quality": {
        const song = getSong(args.id), steps = Number(args.steps), file = `${song.id}-${steps}.wav`;
        const selected = { ...song, file, path: `/preview/${file}`, params: { ...song.params, inference_steps: steps } };
        songs[songs.indexOf(song)] = selected;
        return selected;
      }
      case "select_master":
        return replaceSong({ ...getSong(args.id), master_active: Boolean(args.master) });
      case "master_song": {
        masterEffect = args.effect as MasterEffect | undefined;
        const song = getSong(args.id), options = args.options as MasterOptions, finished = previewMaster(options, masterEffect);
        replaceSong({ ...song, master: { ...finished, status: "separating", result: song.master?.result ?? null, finished_at: null } });
        setTimeout(() => {
          const latest = getSong(args.id);
          if (latest.master?.status === "separating") replaceSong({ ...latest, master_active: true, master: finished });
        }, 4000);
        return undefined;
      }
      case "chosen_master_effect": return masterEffect ?? null;
      case "propose_master": return previewTreatment(getSong(args.id));
      case "master_style": return "electronic";
      case "master_curves": return curves;
      case "pick_master_curve_files": return [{ id: crypto.randomUUID(), name: "reference.wav" }];
      case "create_master_curve": {
        const curve = { id: crypto.randomUUID(), name: String(args.name) };
        curves = [...curves, curve];
        return curve;
      }
      case "cancel_master_curve":
      case "release_master_curve_files": return null;
      case "rename_master_curve": curves = curves.map(curve => curve.id === args.id ? { ...curve, name: String(args.name) } : curve); return null;
      case "delete_master_curve": curves = curves.filter(curve => curve.id !== args.id); return null;
      case "preview_master": return previewPassage(8);
      case "cancel_master_preview": return null;
      case "cancel_master": {
        const song = songs.find(song => song.master?.id === args.id && isMastering(song));
        if (!song?.master) return false;
        replaceSong({ ...song, master: { ...song.master, status: "cancelled" } });
        return true;
      }
      case "remove_master":
        return replaceSong({ ...getSong(args.id), master: null });
      case "stem_models":
        return { models: [{ id: "htdemucs", status: "ready" }] };
      case "flash_cancel_rerender": {
        const index = songs.findIndex(song => song.renditions?.some(item => item.id === args.id));
        if (index < 0) return false;
        const song = songs[index];
        songs[index] = { ...song, renditions: song.renditions?.filter(item => item.id !== args.id) };
        return true;
      }
      case "flash_rerender":
      case "flash_accept_terms":
        throw new Error("flash_consent_required");
      case "generate":
        if ((args.request as Song["params"]).model_selection?.provider === "ace-music-flash") throw new Error("flash_consent_required");
        throw new Error("Command unavailable in browser preview: generate");
      case "flash_terms": return previewFlashTerms;
      case "flash_status": return previewFlashStatus;
      case "model_catalog": {
        const titlePresent = !removedModels.has(setupFixture.title_model.file);
        return {
          ...catalog, loras,
          profiles: profiles.map(profile => ({ ...profile, capabilities: offered(profile.selection, profile.capabilities as ModelAbilities) })),
          expert_mode: settings.expert_mode, selection, recommended_profiles: recommendations,
          hardware, free_bytes: null, models_dir: settings.models_dir, busy: false,
          title_model: { ...setupFixture.title_model, verified: titlePresent, present: titlePresent, partial_bytes: 0 },
          models: catalog.models.map(model => {
            const present = model.provider !== "ace-music-flash" && !removedModels.has(model.file);
            return { ...model, verified: present, present, partial_bytes: 0 };
          }),
        };
      }
      case "import_lora": {
        const adapter = previewFlashImport(args.folder === true);
        return adapter && keepLora(adapter);
      }
      case "remove_lora":
        loras = loras.filter(adapter => adapter.id !== args.id);
        return undefined;
      case "list_lora_suggestions":
        return previewLoraSuggestions(args.selection as ModelSelection);
      case "discover_hugging_face_models":
        return { candidates: discovery, unavailable_repositories: [] };
      case "hugging_face_token_status":
        return huggingFaceTokenConfigured;
      case "set_hugging_face_token":
        return huggingFaceTokenConfigured = Boolean(args.token);
      case "adopt_hugging_face_model": {
        const pin = args.pin as HuggingFacePin;
        const result = discovery.find(item => item.pin.source.repository === pin.source.repository && item.pin.source.path === pin.source.path);
        if (!result) throw new Error("hf_model_unsupported");
        if (result.selection?.provider === "ace-step") {
          const draft = args.draft as ModelSelection;
          return { ...(draft.provider === "ace-step" ? draft : standard), [result.role]: result.pin.source.path };
        }
        return result.selection;
      }
      case "plugin:dialog|message": {
        const [ok, cancel] = (args.buttons as { OkCancelCustom: [string, string] }).OkCancelCustom;
        return window.confirm(String(args.message)) ? ok : cancel;
      }
      case "remove_model": {
        const target = args.target as ModelTarget;
        if (target.kind === "vision") return;
        const files = target.kind === "file" ? [target.file] : catalog.profiles.find(({ selection }) =>
          selection.provider === target.selection.provider && selection.synthesis === target.selection.synthesis &&
          selection.language === target.selection.language)?.files ?? [];
        files.forEach(file => removedModels.add(file));
        return undefined;
      }
      case "select_models":
      case "use_models": {
        selection = args.selection as ModelSelection;
        settings = {
          ...settings, model_provider: selection.provider, synthesis_model: selection.synthesis, lm_model: selection.language,
          model_profiles: { ...settings.model_profiles, [selection.provider]: selection },
        };
        return selection;
      }
      default: throw new Error(`Command unavailable in browser preview: ${command}`);
    }
  }, { shouldMockEvents: true });
}

/** Files the preview makes up are blobs, which the browser plays without the app. */
function playBlobs() {
  const internals = (window as unknown as { __TAURI_INTERNALS__: { convertFileSrc: (path: string, protocol?: string) => string } }).__TAURI_INTERNALS__;
  const { convertFileSrc } = internals;
  internals.convertFileSrc = (path, protocol) => path.startsWith("blob:") ? path : convertFileSrc(path, protocol);
}

import { queryOptions } from "@tanstack/react-query";
import { Channel, invoke } from "@tauri-apps/api/core";
import type { MasterOptions } from "../types";
import type { EffectList, LiveChange, MasterEffect, TrackEffect, WindowChange } from "./types";

async function command<T>(name: string, args?: Record<string, unknown> | ArrayBuffer): Promise<T> {
  try { return await invoke<T>(name, args); }
  catch (error) { throw error instanceof Error ? error : new Error(String(error)); }
}

export const effectApi = {
  search: (request: number) => command<EffectList>("search_master_effects", { request }),
  check: (bundle: string, request: number) => command<EffectList>("check_master_effect", { bundle, request }),
  /** Answers with the last settings once the window is closed. If the effect fails, those `onChange` got are still good. */
  open: (id: string, options: MasterOptions, effect: MasterEffect, request: number, onChange: (change: WindowChange) => void) =>
    command<string | null>("open_master_effect", { id, options, effect, request, changes: new Channel(onChange) }),
  /** Like `open`, next to a passage of the mixer track `source`. */
  openForTrack: (project: string, source: string, effect: MasterEffect, request: number, onChange: (change: WindowChange) => void) =>
    command<string | null>("stem_open_effect", { id: project, source, effect, request, changes: new Channel(onChange) }),
  /** Send the whole mixer track `source` through an effect. The result is a new layer. */
  applyToTrack: (project: string, source: string, effect: MasterEffect, request: number, onProgress: (percent: number) => void) =>
    command<TrackEffect>("stem_apply_effect", { id: project, source, effect, request, progress: new Channel(onProgress) }),
  /** Delete results that only the closed undo history of a mixer needed. */
  cleanTracks: (project: string) => command<void>("stem_clean_effects", { id: project }),
  /** Close the window or stop the search of `request`; a newer one stays untouched. */
  stop: (request: number) => command<void>("stop_master_effect", { request }),
};

export const insertApi = {
  start: (id: string, effect: MasterEffect, rate: number, request: number, onChange: (change: LiveChange) => void) =>
    command<void>("start_master_insert", { id, effect, rate, request, changes: new Channel(onChange) }),
  process: async (audio: ArrayBuffer) => {
    const bytes = await command<ArrayBuffer | number[]>("process_master_insert", audio);
    return Array.isArray(bytes) ? new Uint8Array(bytes).buffer : bytes;
  },
  window: (request: number, show: boolean) => command<void>("master_insert_window", { request, show }),
  settings: (request: number) => command<string>("master_insert_settings", { request }),
  stop: (request: number) => command<void>("stop_master_insert", { request }),
};

/** The result of the last search. Asking for it starts no search. */
export const effectsQuery = () => queryOptions({ queryKey: ["master-effects"], queryFn: () => command<EffectList>("master_effects"), retry: false });

/** The effect of the last run with its settings, which a song itself does not carry. */
export const storedEffectQuery = (song: string, master?: string) => queryOptions({
  queryKey: ["master-effect", song, master], queryFn: () => command<MasterEffect | null>("chosen_master_effect", { id: song }),
  staleTime: 0, gcTime: 0, retry: false,
});

/** The finished effects of a mixer project. The mixer itself adds new ones. */
export const trackEffectsQuery = (project = "") => queryOptions({
  queryKey: ["track-effects", project], queryFn: async () => await command<TrackEffect[] | null>("stem_track_effects", { id: project }) ?? [],
  staleTime: Infinity, gcTime: 0, retry: false, networkMode: "always",
});

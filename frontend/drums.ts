import { invoke } from "@tauri-apps/api/core";
import type { StemLayer } from "./stems";

export const drumPads = ["kick", "snare", "closed_hat", "open_hat"] as const;
export type DrumPad = typeof drumPads[number];
export type PadValues<T> = [T, T, T, T];

export interface DrumHit { pad: DrumPad; frame: number; velocity: number }
export type SampleRef = { builtin: string } | { custom: string };
export interface PadSettings {
  sample: SampleRef; tune: number; decay: number; gain_db: number; pan: number; velocity: number; choke: boolean;
}
export interface DrumKit { id: string; name: string; pads: PadValues<PadSettings> }
export type DrumBlend = "replace" | "layer";
export interface DrumDetection { sensitivity: PadValues<number> }
export interface DrumSession {
  version: 1; source_role: string; blend: DrumBlend; detection: DrumDetection;
  hits: DrumHit[]; kit: DrumKit; offset_ms: number; output_db: number;
}

export const defaultDetection: DrumDetection = { sensitivity: [50, 50, 50, 50] };

export const padIndex = (pad: DrumPad) => drumPads.indexOf(pad);

/** Read IPC bytes that Tauri may deliver either as an ArrayBuffer or as a plain number array. */
function bytes(value: ArrayBuffer | number[]): ArrayBuffer {
  return Array.isArray(value) ? new Uint8Array(value).buffer : value;
}

export const drumApi = {
  detect: (id: string, role: string, detection: DrumDetection) =>
    invoke<DrumHit[]>("stem_drum_detect", { id, role, detection }),
  audition: async (id: string, session: DrumSession, first: number, end: number) =>
    bytes(await invoke<ArrayBuffer | number[]>("stem_drum_audition", { id, request: { session, first, end } })),
  apply: (id: string, session: DrumSession) => invoke<StemLayer>("stem_drum_apply", { id, session }),
  session: (id: string, role: string) => invoke<DrumSession | null>("stem_drum_session", { id, role }),
  kits: () => invoke<DrumKit[]>("stem_drum_kits"),
  saveKit: (kit: DrumKit) => invoke<DrumKit>("stem_drum_save_kit", { kit }),
  pickSample: (title: string) => invoke<string | null>("stem_drum_pick_sample", { title }),
  exportMidi: (title: string, hits: DrumHit[]) => invoke<boolean>("stem_drum_export_midi", { title, hits }),
  importMidi: (id: string, title: string) => invoke<DrumHit[] | null>("stem_drum_import_midi", { id, title }),
};

import { queryOptions } from "@tanstack/react-query";
import { invoke } from "@tauri-apps/api/core";
import type { Song } from "../types";
import type { FlashChordSheet, FlashContinuation, FlashControl, FlashInstallProgress, FlashLeadSheet, FlashLiveStatus, FlashScorePart, FlashSection, FlashStatus, FlashTerms } from "./types";

async function command<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  try { return await invoke<T>(name, args); }
  catch (error) { throw error instanceof Error ? error : new Error(String(error)); }
}

export const flashApi = {
  terms: () => command<FlashTerms>("flash_terms"),
  acceptTerms: (sha256: string) => command<FlashTerms>("flash_accept_terms", { sha256 }),
  resetConsent: () => command<void>("flash_reset_consent"),
  status: () => command<FlashStatus>("flash_status"),
  installRuntime: (repair: boolean) => command<void>("flash_install_runtime", { repair }),
  cancelInstall: () => command<void>("cancel_model_download", { scope: "flash", key: "runtime" }),
  verifyRuntime: () => command<void>("flash_verify_runtime"),
  removeRuntime: () => command<void>("flash_remove_runtime"),
  rerender: (id: string, steps: number) => command<void>("flash_rerender", { id, steps }),
  cancelRerender: (id: string) => command<boolean>("flash_cancel_rerender", { id }),
  selectQuality: (id: string, steps: number) => command<Song>("flash_select_quality", { id, steps }),
  sections: (id: string) => command<FlashSection[]>("flash_sections", { id }),
  continuation: (id: string) => command<FlashContinuation>("flash_continuation", { id }),
  scoreSeconds: (score: string) => command<number>("flash_score_seconds", { score }),
  chordSheet: (id: string) => command<FlashChordSheet>("flash_chord_sheet", { id }),
  leadSheet: (id: string) => command<FlashLeadSheet>("flash_lead_sheet", { id }),
  scoreParts: (id: string) => command<FlashScorePart[]>("flash_score_parts", { id }),
  arrangeScore: (id: string, order: number[]) => command<string>("flash_arrange_score", { id, order }),
  clearSessions: () => command<void>("flash_clear_sessions"),
  live: () => command<FlashLiveStatus | null>("flash_live"),
  control: (songId: string, action: FlashControl) => command<void>("flash_control", { songId, action }),
  pcm: async (songId: string, start: number, frames: number): Promise<ArrayBuffer> => {
    // Tauri's postMessage fallback returns a byte array instead of an ArrayBuffer.
    const bytes = await command<ArrayBuffer | number[]>("flash_pcm", { songId, start, frames });
    return Array.isArray(bytes) ? new Uint8Array(bytes).buffer : bytes;
  },
};

// Below "models", so every model change also refreshes the consent and runtime state.
export const flashTermsQuery = () => queryOptions({ queryKey: ["models", "flash-terms"], queryFn: flashApi.terms });
export const flashStatusQuery = () => queryOptions({ queryKey: ["models", "flash-status"], queryFn: flashApi.status });
export const flashProgressKey = ["flash", "progress"] as const;
export const flashProgressQuery = () => queryOptions<FlashInstallProgress>({ queryKey: flashProgressKey, queryFn: async () => null, enabled: false });

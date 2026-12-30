import type { MasterBand, MasterCompressor, MasterDynamicBand, MasterTrackSettings, MasterTransients } from "./types";

/** The limits of src-tauri/src/mastering/track_settings.rs. Beyond them, what leaked from other tracks becomes audible. */
export const COMPRESSOR_LIMITS: Record<keyof MasterCompressor, readonly [number, number]> = {
  threshold: [0, 20], ratio: [1, 4], attack_ms: [1, 100], release_ms: [20, 1000],
};
export const GAIN_LIMITS = [-6, 3] as const;
export const TRANSIENT_LIMITS = [-6, 4] as const;
export const NEUTRAL_TRANSIENTS: MasterTransients = { attack: 0, sustain: 0 };
export const FREQUENCY_LIMITS: Record<keyof MasterTrackSettings["equalizer"], readonly [number, number]> = {
  low: [30, 500], mid: [150, 8000], high: [1500, 16000],
};

/** The limits of src-tauri/src/mastering/dynamic_eq.rs. */
export const DYNAMIC_LIMITS: Record<keyof MasterDynamicBand, readonly [number, number]> = {
  frequency: [100, 12000], q: [0.5, 4], threshold: [-40, 12], reduction: [0, 6],
};
export const MAX_DYNAMIC_BANDS = 3;

export const MASTER_BANDS = ["low", "mid", "high"] as const;

/** A band with a new gain or frequency. */
export const withBand = (settings: MasterTrackSettings, band: typeof MASTER_BANDS[number], change: Partial<MasterBand>): MasterTrackSettings =>
  ({ ...settings, equalizer: { ...settings.equalizer, [band]: { ...settings.equalizer[band], ...change } } });

/** The longest fade-out in seconds. */
export const LONGEST_FADE_OUT = 15;
export const fadeSeconds = (seconds: number, language: string) => seconds.toLocaleString(language, { style: "unit", unit: "second" });

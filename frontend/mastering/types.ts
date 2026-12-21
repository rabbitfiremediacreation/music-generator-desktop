export const MASTER_PRESETS = ["balanced", "punchy", "warm", "clear"] as const;
export const MASTER_SPECTRA = ["off", "gentle", "strong"] as const;
/** How a louder master treats its peaks. */
export const MASTER_MAXIMIZERS = ["off", "adaptive", "clip", "bands"] as const;
export const MASTER_TRACKS = ["vocals", "drums", "bass", "other"] as const;
export type MasterPreset = typeof MASTER_PRESETS[number];
export type MasterSpectral = typeof MASTER_SPECTRA[number];
export type MasterMaximizer = typeof MASTER_MAXIMIZERS[number];
/** Level changes in decibels, from -3 to 3. */
export type MasterMix = Record<typeof MASTER_TRACKS[number], number>;

export type MasterTrack = typeof MASTER_TRACKS[number];

/** Holds loud passages together. Threshold in dB above the loudness of the track, 1 as ratio switches it off. */
export interface MasterCompressor { threshold: number; ratio: number; attack_ms: number; release_ms: number }
export interface MasterBand { frequency: number; gain: number }
/** Compressor and equalizer of one separated track: shelves for lows and highs, a bell for the mids. */
export interface MasterTrackSettings { compressor: MasterCompressor; equalizer: Record<"low" | "mid" | "high", MasterBand> }
/** Settings per track. A missing track follows the proposal, which has none for silent tracks. */
export type MasterTreatment = Partial<Record<MasterTrack, MasterTrackSettings | null>>;

export interface MasterOptions {
  preset: MasterPreset;
  spectral: MasterSpectral;
  maximizer: MasterMaximizer;
  /** Separate the song first. Only then the mix can change. */
  tracks: boolean;
  mix: MasterMix;
  /** Missing in options stored before per-track settings existed. */
  treatment?: MasterTreatment;
}

export const defaultMasterOptions: MasterOptions = {
  preset: "balanced", spectral: "gentle", maximizer: "off", tracks: true, mix: { vocals: 0, drums: 0, bass: 0, other: 0 },
};

/** How the finished master was made. Loudness in LUFS, silence has none. */
export interface MasterResult {
  options: MasterOptions;
  way: "tracks" | "stereo" | "fallback";
  loudness_before: number | null;
  loudness_after: number | null;
  /** What each separated track got, proposed or chosen. */
  treatment?: MasterTreatment | null;
}

/** The latest mastering run of the active song version and its last finished result. */
export interface SongMaster {
  id: string;
  options: MasterOptions;
  status: "queued" | "separating" | "rendering" | "done" | "error" | "cancelled";
  error: string | null;
  finished_at: string | null;
  result: MasterResult | null;
}

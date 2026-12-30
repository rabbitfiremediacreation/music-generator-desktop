export const MASTER_PRESETS = ["balanced", "punchy", "warm", "clear"] as const;
/** Styles with their own target curve of the tonal balance. Without a chosen style the app detects one from the song. */
export const MASTER_STYLES = ["neutral", "pop", "electronic", "rock", "hip_hop", "acoustic"] as const;
export const MASTER_SPECTRA = ["off", "gentle", "strong"] as const;
/** How a louder master treats its peaks. */
export const MASTER_MAXIMIZERS = ["off", "adaptive", "clip", "bands"] as const;
/** How loud the master gets. Every value but "preset" is a target within ±0.5 LU and a limiting cap. */
export const MASTER_LOUDNESS = ["preset", "streaming", "apple", "loud"] as const;
/** What a master gives up so that a second encoding on TikTok garbles less of it, from the least to the most. */
export const MASTER_TIKTOK = ["full_stereo", "mono_highs", "mono"] as const;
export const MASTER_TRACKS = ["vocals", "drums", "bass", "other"] as const;
export type MasterPreset = typeof MASTER_PRESETS[number];
export type MasterStyle = typeof MASTER_STYLES[number];
/** At 0 % a style stays within the limits of the preset, at 100 % it reaches up to 3 dB beyond them. */
export const DEFAULT_STYLE_AMOUNT = 50;
/** The strength of the low-end control for a song without an earlier master. */
export const DEFAULT_LOW_END = 50;
export type MasterSpectral = typeof MASTER_SPECTRA[number];
export type MasterMaximizer = typeof MASTER_MAXIMIZERS[number];
export type MasterLoudness = typeof MASTER_LOUDNESS[number];
export type MasterTikTok = "off" | typeof MASTER_TIKTOK[number];
/** The passage of a song that a preview plays. */
export type MasterPart = "loudest" | "ending";
/** Level changes in decibels, from -3 to 3. */
export type MasterMix = Record<typeof MASTER_TRACKS[number], number>;

export type MasterTrack = typeof MASTER_TRACKS[number];

/** Holds loud passages together. Threshold in dB above the loudness of the track, 1 as ratio switches it off. */
export interface MasterCompressor { threshold: number; ratio: number; attack_ms: number; release_ms: number }
export interface MasterBand { frequency: number; gain: number }
/** Decibels by which hits and the decay after them rise or fall, from -6 to 4. */
export interface MasterTransients { attack: number; sustain: number }
/**
 * Compressor and equalizer of one separated track: shelves for lows and highs, a bell for the mids. Only the drums
 * shape their transients, missing means neutral.
 */
export interface MasterTrackSettings {
  compressor: MasterCompressor; equalizer: Record<"low" | "mid" | "high", MasterBand>; transients?: MasterTransients;
}
/** Settings per track. A missing track follows the proposal, which has none for silent tracks. */
export type MasterTreatment = Partial<Record<MasterTrack, MasterTrackSettings | null>>;

/** Lowers a range while its peaks rise above the threshold, in dB from the loudness of the song or track. */
export interface MasterDynamicBand { frequency: number; q: number; threshold: number; reduction: number }
/** The dynamic EQ of the whole song and of single tracks. A missing or empty channel is off. */
export type MasterDynamicEq = Partial<Record<"song" | MasterTrack, MasterDynamicBand[]>>;

/** An audio file that was chosen for a new curve. */
export interface CurveFile { id: string; name: string }
/** A target curve that was computed from songs, under the name it has now. `width` is false for older curves that only know the tonal balance. */
export interface MasterCurve { id: string; name: string; width: boolean }
/** How many songs one curve may come from. */
export const MAX_CURVE_SONGS = 20;
export interface CurveProgress { done: number; total: number }

export interface MasterOptions {
  preset: MasterPreset;
  /** Missing while the app detects the style from the song. The options of a finished result name the style it used. */
  style?: MasterStyle | null;
  /** An own curve in place of a style. The backend adds the values it had when the master was started. */
  curve?: { id: string } | null;
  /** How far the style or own curve may reach beyond the limits of the preset, in percent. Missing in options stored before it existed. */
  style_amount?: number;
  /** How firmly a low end above the target curve is lowered, in percent. Missing in options stored before it existed: those masters never had it. */
  low_end?: number;
  /** Missing while the dynamic EQ is off. */
  dynamic_eq?: MasterDynamicEq;
  /** The strength of the exciter in percent. Missing while it is off. */
  exciter?: number;
  /** The hits of the whole song, on top of the preset. Missing while they are neutral. */
  transients?: MasterTransients;
  spectral: MasterSpectral;
  maximizer: MasterMaximizer;
  loudness: MasterLoudness;
  /** Missing in options stored before it existed: those masters never had it. */
  tiktok?: MasterTikTok;
  /** The seconds of the fade-out at the audible end. Missing while it is off. */
  fade_out?: number;
  /** Separate the song first. Only then the mix can change. */
  tracks: boolean;
  mix: MasterMix;
  /** Missing in options stored before per-track settings existed. */
  treatment?: MasterTreatment;
}

export const defaultMasterOptions: MasterOptions = {
  preset: "balanced", style_amount: DEFAULT_STYLE_AMOUNT, low_end: DEFAULT_LOW_END, spectral: "gentle", maximizer: "off", loudness: "preset", tiktok: "off", tracks: true, mix: { vocals: 0, drums: 0, bass: 0, other: 0 },
};

/** How the finished master was made. Loudness in LUFS, silence has none. Older masters lack the rest. */
export interface MasterResult {
  options: MasterOptions;
  way: "tracks" | "stereo" | "fallback";
  loudness_before: number | null;
  loudness_after: number | null;
  /** In dBTP. */
  true_peak?: number | null;
  /** Estimated dB by which the limiting lowered the loudest hundredth of the song. */
  limiting?: number | null;
  /** Estimated dB by which the limiting lowered the highest peak. */
  deepest?: number | null;
  /** The limiting is deep enough to be heard as distortion or pumping. */
  audible?: boolean;
  /** How the master ended up against its loudness target. Missing for the loudness of the preset. */
  reach?: "reached" | "capped" | "missed" | null;
  /** What each separated track got, proposed or chosen. */
  treatment?: MasterTreatment | null;
  /** The name of the VST 3 effect it went through. */
  effect?: string;
  /** Why it fell back to the stereo mix. */
  fallback?: string;
}

/** The latest mastering run of the active song version and its last finished result. */
export interface SongMaster {
  id: string;
  options: MasterOptions;
  /** The name of the chosen VST 3 effect. Its settings are only loaded for the dialog. */
  effect?: string;
  status: "queued" | "separating" | "rendering" | "done" | "error" | "cancelled";
  error: string | null;
  finished_at: string | null;
  result: MasterResult | null;
}

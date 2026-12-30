import type { MasterOptions, MasterTrack, MasterTransients, MasterTreatment } from "../types";
import type { OutputLevel } from "../output-level";

/** Measurements and the loudest passage, in seconds, for the current source file. */
export interface Recordings {
  start: number;
  seconds: number;
  /** When the song was last heard. */
  end: number;
  loudness: number | null;
  tracks: Partial<Record<MasterTrack, number | null>>;
}

/** Native decisions based on the input, including a resolved custom style curve. */
export interface MasterPlan {
  balance: [number, number, number, number];
  width: number;
  threshold: number;
  ratio: number;
  impact: MasterTransients;
  /** The gain of the harmonics, zero while the exciter is off. */
  exciter: number;
  gain: number;
  ceiling: number;
}

export interface LiveSettings {
  plan: MasterPlan;
  recordings: Recordings;
  options: MasterOptions;
  proposal?: MasterTreatment;
  original: boolean;
  matchLoudness: boolean;
}

export interface LiveMeters {
  level: OutputLevel;
  peaks: number[];
}

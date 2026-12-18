/**
 * Genre-specific vocabulary. Every other musical decision is shared between palettes.
 * All palettes use equally long lists, so each one supplies the same share of the prompts.
 */
export interface Palette {
  genres: readonly string[];
  drums: readonly string[];
  basses: readonly string[];
  /** Instruments that introduce the motif; they open a sentence. */
  leads: readonly string[];
  /** Sounds that carry the harmony. */
  chords: readonly string[];
  /** Instruments that answer the motif in instrumental prompts. */
  soloists: readonly string[];
  /** Colours that join for the fullest section. */
  layers: readonly string[];
}

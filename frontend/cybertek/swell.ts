/** How much of the range between quiet and loud is forgotten with every row. */
const forget = .04;
const trough = .2;
/** How fast a wave builds up and runs out, per row. */
const attack = .6, release = .35;

/** Turns the loudness of a moment, relative to the moments before it, into the lift of a wave with a round crest. */
export class Swell {
  #quiet?: number;
  #loud = 0;
  #lift = .5;

  /** Returns the lift from the trough, .2, to the crest, 1. Steady sound stays in between. */
  lift(curve: Float32Array): number {
    const loudness = curve.reduce((sum, value) => sum + value * value, 0) / curve.length;
    this.#quiet = Math.min(loudness, this.#quiet === undefined ? loudness : this.#quiet + (loudness - this.#quiet) * forget);
    this.#loud = Math.max(loudness, this.#loud + (loudness - this.#loud) * forget);
    const range = this.#loud - this.#quiet;
    const crest = range > loudness * .05 ? (loudness - this.#quiet) / range : .5;
    const target = trough + (1 - trough) * crest;
    this.#lift += (target - this.#lift) * (target > this.#lift ? attack : release);
    return this.#lift;
  }
}

const FLOOR_DB = -60;
const FALL_DB_PER_SECOND = 26;

/** Moves one meter like the app does: up at once, down by 26 dB per second, on a scale from −60 to 0 dBFS. */
export class MeterBallistics {
  #db = FLOOR_DB;
  #last = 0;

  /** Returns the new height from 0 to 1. Calling it twice for the same frame changes nothing. */
  next(peak: number, now: number): number {
    const elapsed = Math.min(0.25, (now - this.#last) / 1000);
    this.#last = now;
    const current = peak > 0 ? 20 * Math.log10(peak) : FLOOR_DB;
    this.#db = Math.min(0, Math.max(FLOOR_DB, current, this.#db - elapsed * FALL_DB_PER_SECOND));
    return 1 - this.#db / FLOOR_DB;
  }
}

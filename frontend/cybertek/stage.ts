const changeSeconds = 1.8;
/** Scan line, torn slices and condensing pixels, as numbered in the shader. */
const changeStyles = 3;

type Slot = 0 | 1;
/** Fetches the picture of an item and returns the function that puts it into the slot. Items without a picture return nothing. */
type Load<T> = (item: T, slot: Slot) => Promise<(() => void) | undefined>;

/**
 * Keeps track of what is on show. Two texture slots take turns, so that the leaving item
 * stays visible while the next one materializes.
 */
export class Stage<T> {
  readonly #load: Load<T>;
  #wanted?: T;
  #current?: T;
  #previous?: T;
  #slot: Slot = 0;
  #style = 0;
  #startedAt?: number;

  constructor(load: Load<T>) {
    this.#load = load;
  }

  /** Slot of the current item. The other slot holds the leaving one. */
  get slot(): Slot { return this.#slot; }
  get current(): T | undefined { return this.#current; }
  get previous(): T | undefined { return this.#previous; }
  get style(): number { return this.#style; }

  /** Start a change as soon as the picture is ready. A later choice wins over a slower earlier one. */
  async show(item: T): Promise<void> {
    if (item === this.#wanted) return;
    this.#wanted = item;
    const slot = this.#slot === 0 ? 1 : 0;
    const place = await this.#load(item, slot);
    if (item !== this.#wanted) return;
    place?.();
    this.#slot = slot;
    this.#previous = this.#current;
    this.#current = item;
    this.#style = (this.#style + 1) % changeStyles;
    this.#startedAt = undefined;
  }

  /** Progress of the change from 0 to 1. A still picture skips it. */
  progress(seconds: number, still: boolean): number {
    this.#startedAt ??= seconds;
    if (still) this.#startedAt = -Infinity;
    return Math.min(1, (seconds - this.#startedAt) / changeSeconds);
  }
}

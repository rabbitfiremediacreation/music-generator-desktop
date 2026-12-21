import { Ear, EAR_SAMPLES, type Moment } from "../demoPlayer";

/** Streams one song at a time and hears what sounds right now. */
export class SongPlayer {
  readonly #audio = new Audio();
  #context?: AudioContext;
  #ear?: Ear;

  constructor(onChange: () => void, onEnd: () => void) {
    this.#audio.preload = "none";
    this.#audio.addEventListener("ended", onEnd);
    for (const event of ["play", "pause", "waiting", "playing", "timeupdate"]) this.#audio.addEventListener(event, onChange);
  }

  get playing(): boolean { return !this.#audio.paused; }
  get time(): number { return this.#audio.currentTime; }

  /** Must run in a click handler the first time, because browsers block audio before a gesture. */
  async play(source: string): Promise<void> {
    if (!this.#context) {
      this.#context = new AudioContext();
      const analyser = new AnalyserNode(this.#context, { fftSize: EAR_SAMPLES });
      this.#context.createMediaElementSource(this.#audio).connect(analyser).connect(this.#context.destination);
      this.#ear = new Ear(analyser);
    }
    if (this.#audio.getAttribute("src") !== source) this.#audio.src = source;
    await Promise.all([this.#context.resume(), this.#audio.play()]);
  }

  pause(): void { this.#audio.pause(); }

  seek(seconds: number): void { this.#audio.currentTime = seconds; }

  moment(): Moment { return this.playing && this.#ear ? this.#ear.listen() : null; }
}

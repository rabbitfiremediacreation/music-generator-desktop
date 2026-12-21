export type Moment = { audio: AudioBuffer; seconds: number } | null;

/** A player on the page. Only one of them sounds at a time, and the city moves with it. */
export interface DemoPlayer {
  /** What sounds right now, or null in silence. */
  moment(): Moment;
}

/** Samples that the analysis of the app needs around the moment it reads. */
export const EAR_SAMPLES = 2048;

/** Hears what passes an analyser, in the shape that the analysis of the app reads. */
export class Ear {
  readonly #samples = new Float32Array(EAR_SAMPLES);
  readonly #audio: AudioBuffer;

  constructor(private readonly analyser: AnalyserNode) {
    this.#audio = { sampleRate: analyser.context.sampleRate, length: EAR_SAMPLES, getChannelData: () => this.#samples } as unknown as AudioBuffer;
  }

  listen(): Moment {
    this.analyser.getFloatTimeDomainData(this.#samples);
    return { audio: this.#audio, seconds: EAR_SAMPLES / 2 / this.#audio.sampleRate };
  }
}

/** Tells the page that `player` is about to sound, so that the others stop. */
export const announcePlay = (player: DemoPlayer) => document.dispatchEvent(new CustomEvent("demo-play", { detail: player }));

export const onDemoPlay = (listener: (player: DemoPlayer) => void, signal: AbortSignal) =>
  document.addEventListener("demo-play", event => listener((event as CustomEvent<DemoPlayer>).detail), { signal });

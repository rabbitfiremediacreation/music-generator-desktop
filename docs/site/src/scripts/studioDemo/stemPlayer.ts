import { Ear, EAR_SAMPLES, type Moment } from "../demoPlayer";

const FADE_SECONDS = 0.04;
const START_DELAY_SECONDS = 0.05;
const METER_SAMPLES = 1024;

interface Stem { buffer: AudioBuffer; gain: GainNode; meter: AnalyserNode; source?: AudioBufferSourceNode }

/** Plays the separated tracks of one song in sync, as a loop with a mute switch and a peak meter per track. */
export class StemPlayer {
  #context?: AudioContext;
  #master?: AnalyserNode;
  #ear?: Ear;
  #stems = new Map<string, Stem>();
  #muted = new Set<string>();
  #samples = new Float32Array(METER_SAMPLES);
  #startedAt = 0;
  #position = 0;
  #loading?: Promise<void>;
  playing = false;

  constructor(private readonly urls: Readonly<Record<string, string>>, readonly duration: number) {}

  /** Seconds into the song. */
  get time(): number {
    if (!this.playing || !this.#context) return this.#position;
    return (this.#position + Math.max(0, this.#context.currentTime - this.#startedAt)) % this.duration;
  }

  /** Must run in a click handler the first time, because browsers block audio before a gesture. */
  async play(): Promise<void> {
    this.#context ??= new AudioContext();
    void this.#context.resume();
    await (this.#loading ??= this.#load(this.#context).catch(error => { this.#loading = undefined; throw error; }));
    if (!this.playing) this.#start(this.#context);
  }

  pause(): void {
    if (!this.playing) return;
    this.#stop();
    void this.#context?.suspend();
  }

  seek(seconds: number): void {
    const wasPlaying = this.playing;
    if (wasPlaying) this.#stop();
    this.#position = seconds % this.duration;
    if (wasPlaying && this.#context) this.#start(this.#context);
  }

  isMuted(name: string): boolean {
    return this.#muted.has(name);
  }

  toggle(name: string): void {
    if (!this.#muted.delete(name)) this.#muted.add(name);
    const gain = this.#stems.get(name)?.gain.gain;
    if (gain && this.#context) gain.setTargetAtTime(this.isMuted(name) ? 0 : 1, this.#context.currentTime, FADE_SECONDS);
  }

  /** Current peak of one track, or of the whole mix without a name, from 0 to 1. */
  peak(name?: string): number {
    const meter = name ? this.#stems.get(name)?.meter : this.#master;
    if (!meter || !this.playing) return 0;
    meter.getFloatTimeDomainData(this.#samples);
    return this.#samples.reduce((loudest, sample) => Math.max(loudest, Math.abs(sample)), 0);
  }

  /** The whole mix as it sounds now, or null in silence. */
  moment(): Moment {
    return this.playing && this.#ear ? this.#ear.listen() : null;
  }

  async #load(context: AudioContext): Promise<void> {
    const master = new AnalyserNode(context, { fftSize: EAR_SAMPLES });
    master.connect(context.destination);
    this.#master = master;
    this.#ear = new Ear(master);

    await Promise.all(Object.entries(this.urls).map(async ([name, url]) => {
      const response = await fetch(url);
      if (!response.ok) throw new Error(`Could not load ${name}: ${response.status}`);
      const buffer = await context.decodeAudioData(await response.arrayBuffer());
      const gain = new GainNode(context, { gain: this.isMuted(name) ? 0 : 1 });
      const meter = new AnalyserNode(context, { fftSize: METER_SAMPLES });
      gain.connect(meter).connect(master);
      this.#stems.set(name, { buffer, gain, meter });
    }));
  }

  #start(context: AudioContext): void {
    const startAt = context.currentTime + START_DELAY_SECONDS;
    for (const stem of this.#stems.values()) {
      stem.source = new AudioBufferSourceNode(context, { buffer: stem.buffer, loop: true, loopEnd: this.duration });
      stem.source.connect(stem.gain);
      stem.source.start(startAt, this.#position);
    }
    this.#startedAt = startAt;
    this.playing = true;
  }

  #stop(): void {
    this.#position = this.time;
    this.playing = false;
    for (const stem of this.#stems.values()) stem.source?.stop();
  }
}

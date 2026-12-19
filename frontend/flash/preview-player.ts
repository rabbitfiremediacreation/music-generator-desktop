import { flashApi } from "./api";

const RATE = 48_000;
const CHANNELS = 2;
const CHUNK = 2 * RATE;
const MIN_CHUNK = RATE / 2;
const AHEAD_SECONDS = 10;
const PUMP_MS = 400;
const START_DELAY = 0.15;

interface Segment { at: number; start: number; frames: number }

function decode(context: AudioContext, bytes: ArrayBuffer): AudioBuffer {
  const samples = new DataView(bytes);
  const frames = Math.floor(bytes.byteLength / (4 * CHANNELS));
  const buffer = context.createBuffer(CHANNELS, frames, RATE);
  for (let channel = 0; channel < CHANNELS; channel++) {
    const target = buffer.getChannelData(channel);
    for (let frame = 0; frame < frames; frame++) target[frame] = samples.getFloat32((frame * CHANNELS + channel) * 4, true);
  }
  return buffer;
}

/**
 * Plays the confirmed part of a song while the rest is generated.
 * Each chunk starts exactly where the previous one ends, and at most ten seconds are held in memory.
 */
export class PreviewPlayer {
  private readonly context = new AudioContext({ sampleRate: RATE });
  private readonly gain = this.context.createGain();
  private readonly sources = new Set<AudioBufferSourceNode>();
  private segments: Segment[] = [];
  private committed = 0;
  private finished = false;
  private next = 0;
  private scheduledUntil = 0;
  private loading = false;
  private closed = false;
  private readonly timer: ReturnType<typeof setInterval>;

  constructor(private readonly songId: string, volume: number, private readonly onError: (error: unknown) => void) {
    this.gain.gain.value = volume;
    this.gain.connect(this.context.destination);
    this.timer = setInterval(() => void this.pump(), PUMP_MS);
  }

  /** Tell the player how many frames exist and whether more will follow. */
  update(committed: number, finished: boolean) {
    this.committed = Math.max(this.committed, committed);
    this.finished = finished;
    void this.pump();
  }

  /** Song position that is audible now, in seconds. */
  get position(): number {
    const now = this.context.currentTime;
    const current = this.segments.filter(segment => segment.at <= now).at(-1);
    return current ? (current.start + Math.min(current.frames, (now - current.at) * RATE)) / RATE : 0;
  }

  close() {
    if (this.closed) return;
    this.closed = true;
    clearInterval(this.timer);
    this.sources.forEach(source => source.stop());
    void this.context.close();
  }

  private async pump() {
    if (this.loading || this.closed) return;
    this.loading = true;
    try {
      while (!this.closed && this.wantsMore()) await this.schedule();
    } catch (error) {
      if (!this.closed) { this.close(); this.onError(error); }
    } finally { this.loading = false; }
  }

  private wantsMore(): boolean {
    const ready = this.committed - this.next;
    return ready > 0 && (this.finished || ready >= MIN_CHUNK) && this.scheduledUntil - this.context.currentTime < AHEAD_SECONDS;
  }

  private async schedule() {
    const start = this.next;
    const bytes = await flashApi.pcm(this.songId, start, Math.min(CHUNK, this.committed - start));
    if (this.closed) return;
    const buffer = decode(this.context, bytes);
    if (!buffer.length) throw new Error("flash_audio_invalid");
    const source = this.context.createBufferSource();
    source.buffer = buffer;
    source.connect(this.gain);
    source.onended = () => this.sources.delete(source);
    const at = Math.max(this.scheduledUntil, this.context.currentTime + START_DELAY);
    source.start(at);
    this.sources.add(source);
    this.segments = [...this.segments.slice(-8), { at, start, frames: buffer.length }];
    this.next = start + buffer.length;
    this.scheduledUntil = at + buffer.length / RATE;
  }
}

import { songVersions, type SongVersion } from "./playback";
import type { Song } from "../types";

const FADE_SECONDS = 0.012;
const LEAD_SECONDS = 0.02;

interface Voice { source: AudioBufferSourceNode; gain: GainNode; level: number; at: number }

/**
 * Holds the original and the master of one song in memory and exchanges them without a gap.
 * It offers the part of an audio element that the waveform needs, so the waveform can control it.
 */
export class Deck extends EventTarget {
  readonly seeking = false;
  src = "";
  paused = true;
  muted = false;
  playbackRate = 1;
  private readonly context = new AudioContext();
  private readonly output = this.context.createGain();
  private readonly recordings = new Map<string, Promise<AudioBuffer>>();
  private heard: { version: SongVersion; buffer: AudioBuffer } | null = null;
  private wanted: SongVersion | null = null;
  private voices: Voice[] = [];
  private position = 0;
  private startedAt = 0;

  constructor(private readonly read: (version: SongVersion) => Promise<ArrayBuffer>) {
    super();
    this.output.connect(this.context.destination);
  }

  get currentSrc() { return this.src; }
  get duration() { return this.heard?.buffer.duration ?? 0; }
  get ended() { return this.duration > 0 && this.currentTime >= this.duration; }
  get volume() { return this.output.gain.value; }
  set volume(volume: number) { this.output.gain.value = volume; }
  get currentTime() {
    const played = this.paused ? 0 : Math.max(0, this.context.currentTime - this.startedAt);
    return Math.min(this.duration, this.position + played);
  }
  set currentTime(seconds: number) {
    this.position = seconds;
    if (!this.paused) this.begin();
    this.dispatchEvent(new Event("timeupdate"));
  }

  canPlayType() { return "probably"; }
  removeAttribute() { this.src = ""; }

  /**
   * Continue with the version that the song uses now, and keep the other one ready.
   * Resolves to false if a later call or the end of the deck made this one obsolete, even if reading failed.
   * `bytes` spares reading that version again.
   */
  async hear(song: Song, bytes?: ArrayBuffer): Promise<boolean> {
    const versions = songVersions(song), [version] = versions;
    this.wanted = version;
    this.forgetAllExcept(versions);
    const buffer = await this.recording(version, bytes && Promise.resolve(bytes))
      .catch(error => { if (this.wanted === version) throw error; });
    if (!buffer || this.wanted !== version) return false;
    if (this.heard?.version.key !== version.key || this.heard.version.level !== version.level) {
      this.heard = { version, buffer };
      if (!this.paused) this.start(this.nextStart());
    }
    versions.forEach(other => void this.recording(other).catch(() => {}));
    return true;
  }

  async play() {
    if (this.paused) {
      if (this.ended) this.position = 0;
      this.paused = false;
      this.begin();
      this.dispatchEvent(new Event("play"));
    }
    await this.context.resume();
  }

  pause() {
    if (this.paused) return;
    this.position = this.currentTime;
    this.paused = true;
    this.voices.forEach(({ source }) => source.stop());
    this.voices = [];
    this.context.suspend().catch(() => {});
    this.dispatchEvent(new Event("pause"));
  }

  close() {
    this.pause();
    this.wanted = null;
    this.recordings.clear();
    void this.context.close();
  }

  /** Let the timeline run from the current position. */
  private begin() {
    this.startedAt = this.nextStart();
    this.start(this.startedAt);
  }

  /**
   * A start in the past would shift a voice against the timeline, and a start within a fade would cut that fade.
   * The lead is longer than a fade, so it prevents both.
   */
  private nextStart() {
    return this.onSample(Math.max(this.context.currentTime, this.voices.at(-1)?.at ?? 0) + LEAD_SECONDS);
  }

  private onSample(seconds: number) { return Math.round(seconds * this.context.sampleRate) / this.context.sampleRate; }

  /**
   * Play the heard version from the place that the timeline reaches then. All voices share this timeline,
   * so the latest one fades into the new one at exactly the same sample.
   */
  private start(at: number) {
    if (!this.heard) return;
    const { version: { level }, buffer } = this.heard, previous = this.voices.at(-1), first = previous ? 0 : level;
    const source = this.context.createBufferSource(), gain = this.context.createGain();
    source.buffer = buffer;
    source.connect(gain).connect(this.output);
    const voice = { source, gain, level, at };
    source.onended = () => this.leave(voice);
    this.voices.push(voice);
    gain.gain.value = first;
    gain.gain.setValueAtTime(first, at);
    gain.gain.linearRampToValueAtTime(level, at + FADE_SECONDS);
    if (previous) this.fadeOut(previous, at);
    source.start(at, this.onSample(this.position + at - this.startedAt));
  }

  private fadeOut({ source, gain, level }: Voice, at: number) {
    gain.gain.setValueAtTime(level, at);
    gain.gain.linearRampToValueAtTime(0, at + FADE_SECONDS);
    source.stop(at + FADE_SECONDS);
  }

  /** The song is over when the latest voice ends. Earlier ones were only faded out. */
  private leave(voice: Voice) {
    const last = voice === this.voices.at(-1);
    this.voices = this.voices.filter(other => other !== voice);
    if (last) this.finish();
  }

  private finish() {
    this.pause();
    this.position = this.duration;
    this.dispatchEvent(new Event("ended"));
  }

  private recording(version: SongVersion, bytes?: Promise<ArrayBuffer>): Promise<AudioBuffer> {
    const known = this.recordings.get(version.key);
    if (known) return known;
    const recording = (bytes ?? this.read(version)).then(encoded => this.context.decodeAudioData(encoded));
    this.recordings.set(version.key, recording);
    recording.catch(() => this.recordings.delete(version.key));
    return recording;
  }

  private forgetAllExcept(versions: SongVersion[]) {
    for (const key of this.recordings.keys()) if (!versions.some(version => version.key === key)) this.recordings.delete(key);
  }
}

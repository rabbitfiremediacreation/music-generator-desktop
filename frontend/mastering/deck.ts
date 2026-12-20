import { songVersions, type SongVersion } from "./playback";
import type { Song } from "../types";

const FADE_SECONDS = 0.012;
const LEAD_SECONDS = 0.02;

interface Voice { source: AudioBufferSourceNode; gain: GainNode; level: number }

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
  private wanted = "";
  private voice: Voice | null = null;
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
    if (!this.paused) this.start(this.nextStart());
    this.dispatchEvent(new Event("timeupdate"));
  }

  canPlayType() { return "probably"; }
  removeAttribute() { this.src = ""; }

  /**
   * Continue with the version that the song uses now, and keep the other one ready.
   * Resolves to false if a later call chose another version. `bytes` spares reading that version again.
   */
  async hear(song: Song, bytes?: ArrayBuffer): Promise<boolean> {
    const versions = songVersions(song), [version] = versions;
    this.wanted = version.key;
    this.forgetAllExcept(versions);
    const buffer = await this.recording(version, bytes && Promise.resolve(bytes));
    if (this.wanted !== version.key) return false;
    if (this.heard?.version.key !== version.key || this.heard.version.level !== version.level) {
      this.heard = { version, buffer };
      if (!this.paused) this.exchange();
    }
    versions.forEach(other => void this.recording(other).catch(() => {}));
    return true;
  }

  async play() {
    if (this.paused) {
      if (this.ended) this.position = 0;
      this.paused = false;
      this.start(this.nextStart());
      this.dispatchEvent(new Event("play"));
    }
    await this.context.resume();
  }

  pause() {
    if (this.paused) return;
    this.position = this.currentTime;
    this.paused = true;
    this.voice?.source.stop();
    this.voice = null;
    this.context.suspend().catch(() => {});
    this.dispatchEvent(new Event("pause"));
  }

  close() {
    this.pause();
    this.recordings.clear();
    void this.context.close();
  }

  /** The voices share one timeline, so the new one starts at exactly the sample that the old one reaches. */
  private exchange() {
    const at = this.nextStart();
    this.position += at - this.startedAt;
    this.start(at);
  }

  /**
   * A start in the past would shift a voice against the timeline, and a start within a fade would cut that fade.
   * The lead is longer than a fade, so it prevents both.
   */
  private nextStart() {
    return this.onSample(Math.max(this.context.currentTime, this.voice ? this.startedAt : 0) + LEAD_SECONDS);
  }

  private onSample(seconds: number) { return Math.round(seconds * this.context.sampleRate) / this.context.sampleRate; }

  /** Play the heard version from the current position. A voice that still sounds fades into the new one. */
  private start(at: number) {
    if (!this.heard) return;
    const { version: { level }, buffer } = this.heard, previous = this.voice, first = previous ? 0 : level;
    const source = this.context.createBufferSource(), gain = this.context.createGain();
    source.buffer = buffer;
    source.connect(gain).connect(this.output);
    source.onended = () => { if (this.voice?.source === source) this.finish(); };
    this.voice = { source, gain, level };
    this.startedAt = at;
    gain.gain.value = first;
    gain.gain.setValueAtTime(first, at);
    gain.gain.linearRampToValueAtTime(level, at + FADE_SECONDS);
    if (previous) this.fadeOut(previous, at);
    source.start(at, this.onSample(this.position));
  }

  private fadeOut({ source, gain, level }: Voice, at: number) {
    gain.gain.setValueAtTime(level, at);
    gain.gain.linearRampToValueAtTime(0, at + FADE_SECONDS);
    source.stop(at + FADE_SECONDS);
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

import { songVersions, type SongVersion } from "./playback";
import type { Transport } from "./live/insert";
import type { Song } from "../types";

const FADE_SECONDS = 0.012;
const LEAD_SECONDS = 0.02;

interface Source { source: AudioBufferSourceNode; gain: GainNode }
interface Voice { sources: Source[]; level: number; at: number; monitor?: DeckMonitor; envelope?: AudioBufferSourceNode }

/** The original, followed by any aligned stems. Every input shares the waveform's clock. */
export interface DeckMonitor {
  buffers: AudioBuffer[];
  inputs: AudioNode[];
  output: AudioNode;
  transport?: (clock: Transport) => void;
  latency?: () => number;
  dispose: () => void;
}

interface Passage { start: number; end: number; resume: number; fade: AudioBuffer }

/** Fade five milliseconds on both sides of the cut. One control signal gates every
 * input on the sample clock, even when the window is in the background. */
function passageFade(context: AudioContext, seconds: number) {
  const length = Math.max(1, Math.round(seconds * context.sampleRate));
  const buffer = context.createBuffer(1, length, context.sampleRate);
  const samples = buffer.getChannelData(0);
  const edge = Math.min(Math.round(context.sampleRate * .005), Math.floor(length / 4));
  samples.fill(1);
  for (let i = 0; i < edge; i++) samples[i] = samples[length - 1 - i] = i / edge;
  return buffer;
}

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
  readonly context = new AudioContext();
  private readonly output = this.context.createGain();
  private readonly recordings = new Map<string, Promise<AudioBuffer>>();
  private heard: { version: SongVersion; buffer: AudioBuffer } | null = null;
  private wanted: SongVersion | null = null;
  private voices: Voice[] = [];
  private position = 0;
  private startedAt = 0;
  private monitor?: DeckMonitor;
  private passage?: Passage;

  constructor(private readonly read: (version: SongVersion) => Promise<ArrayBuffer>) {
    super();
    this.output.connect(this.context.destination);
  }

  get currentSrc() { return this.src; }
  get duration() { return this.monitor?.buffers[0].duration ?? this.heard?.buffer.duration ?? 0; }
  get ended() { return this.duration > 0 && this.currentTime >= this.duration; }
  get volume() { return this.output.gain.value; }
  set volume(volume: number) { this.output.gain.value = volume; }
  /** Feed the output meter from the selected recording at the current playhead. */
  meterSample() {
    if (this.paused || !this.heard || this.monitor) return null;
    return { buffer: this.heard.buffer, time: this.currentTime, gain: this.heard.version.level };
  }
  get currentTime() {
    const latency = this.monitor?.latency?.() ?? 0;
    const played = this.paused ? 0 : Math.max(0, this.context.currentTime - this.startedAt - latency);
    return this.atPosition(this.position + played);
  }
  set currentTime(seconds: number) {
    if (this.passage && (seconds < this.passage.start || seconds >= this.passage.end)) this.setPassage();
    this.position = seconds;
    if (!this.paused) this.begin();
    this.dispatchEvent(new Event("timeupdate"));
  }

  canPlayType() { return "probably"; }
  removeAttribute() { this.src = ""; }

  original(song: Song) {
    return this.recording(songVersions(song).find(version => !version.master)!);
  }

  /** Audition a temporary signal without changing the saved version or its playback gain. */
  monitorThrough(monitor: DeckMonitor) {
    monitor.output.connect(this.output);
    this.monitor = monitor;
    if (!this.paused) this.start(this.nextStart(), true);
    return {
      addTracks: (tracks: AudioBuffer[]) => {
        if (this.monitor !== monitor) return;
        monitor.buffers.push(...tracks);
        if (!this.paused) this.start(this.nextStart());
      },
      close: () => {
        if (this.monitor !== monitor) return;
        if (this.passage) this.stopPassage();
        this.monitor = undefined;
        if (this.paused) monitor.dispose();
        else this.start(this.nextStart());
      },
    };
  }

  get looping() { return !!this.passage; }

  async playPassage(start: number, seconds: number) {
    if (!this.monitor || start >= this.duration || seconds <= 0) return;
    const end = Math.min(this.duration, start + seconds);
    this.setPassage({ start, end, resume: this.currentTime, fade: passageFade(this.context, end - start) });
    this.currentTime = start;
    await this.play();
  }

  stopPassage() {
    if (!this.passage) return;
    this.pause();
    const { resume } = this.passage;
    this.setPassage();
    this.currentTime = resume;
  }

  private setPassage(passage?: Passage) {
    this.passage = passage;
    this.dispatchEvent(new Event("loopchange"));
  }

  private atPosition(position: number) {
    const range = this.passage;
    if (!range) return Math.min(position, this.duration);
    return range.start + (position - range.start) % (range.end - range.start);
  }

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
      if (!this.paused && !this.monitor) this.start(this.nextStart());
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
    const detached = new Set<DeckMonitor>();
    for (const voice of this.voices) {
      for (const { source } of voice.sources) source.stop();
      voice.envelope?.stop();
      if (voice.monitor && voice.monitor !== this.monitor) detached.add(voice.monitor);
    }
    this.voices = [];
    detached.forEach(monitor => monitor.dispose());
    this.context.suspend().catch(() => {});
    this.dispatchEvent(new Event("pause"));
  }

  close() {
    this.pause();
    this.monitor?.dispose();
    this.monitor = undefined;
    this.wanted = null;
    this.recordings.clear();
    void this.context.close();
  }

  /** Let the timeline run from the current position. */
  private begin() {
    this.startedAt = this.nextStart();
    this.start(this.startedAt, true);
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
  private start(at: number, transport = false) {
    if (!this.heard) return;
    const monitor = this.monitor, previous = this.voices.at(-1);
    const level = monitor ? 1 : this.heard.version.level, first = previous ? 0 : level;
    const offset = this.onSample(this.atPosition(this.position + at - this.startedAt));
    if (transport && monitor?.transport) {
      const sample = (seconds: number) => Math.round(seconds * this.context.sampleRate);
      monitor.transport({
        at: sample(at), offset: sample(offset),
        loopStart: sample(this.passage?.start ?? 0), loopEnd: sample(this.passage?.end ?? 0),
      });
    }
    const envelope = this.passage && this.context.createBufferSource();
    if (envelope && this.passage) {
      envelope.buffer = this.passage.fade;
      envelope.loop = true;
      envelope.start(at, offset - this.passage.start);
    }
    const sources = (monitor?.buffers ?? [this.heard.buffer]).map((buffer, index) => {
      const source = this.context.createBufferSource(), gain = this.context.createGain();
      source.buffer = buffer;
      const input = monitor?.inputs[index] ?? this.output;
      source.connect(gain);
      if (this.passage && envelope) {
        source.loop = true;
        source.loopStart = this.passage.start;
        source.loopEnd = this.passage.end;
        const gate = this.context.createGain();
        gate.gain.value = 0;
        envelope.connect(gate.gain);
        gain.connect(gate).connect(input);
      } else gain.connect(input);
      gain.gain.value = first;
      gain.gain.setValueAtTime(first, at);
      gain.gain.linearRampToValueAtTime(level, at + FADE_SECONDS);
      source.start(at, offset);
      return { source, gain };
    });
    const voice = { sources, level, at, monitor, envelope };
    sources[0].source.onended = () => {
      const delay = voice.monitor?.latency?.() ?? 0;
      const remaining = at + this.duration - offset + delay - this.context.currentTime;
      if (delay && remaining > 0 && voice === this.voices.at(-1)) {
        setTimeout(() => this.leave(voice), remaining * 1000);
      } else this.leave(voice);
    };
    this.voices.push(voice);
    if (previous) this.fadeOut(previous, at);
  }

  private fadeOut({ sources, level, envelope }: Voice, at: number) {
    envelope?.stop(at + FADE_SECONDS);
    for (const { source, gain } of sources) {
      gain.gain.setValueAtTime(level, at);
      gain.gain.linearRampToValueAtTime(0, at + FADE_SECONDS);
      source.stop(at + FADE_SECONDS);
    }
  }

  /** The song is over when the latest voice ends. Earlier ones were only faded out. */
  private leave(voice: Voice) {
    if (!this.voices.includes(voice)) return;
    const last = voice === this.voices.at(-1);
    this.voices = this.voices.filter(other => other !== voice);
    if (voice.monitor && voice.monitor !== this.monitor && !this.voices.some(other => other.monitor === voice.monitor)) {
      voice.monitor.dispose();
    }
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

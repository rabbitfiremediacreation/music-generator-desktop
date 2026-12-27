import { vi } from "vitest";

const fakeGain = () => {
  const ramps: [level: number, at: number][] = [], record = (level: number, at: number) => { ramps.push([level, at]); };
  return { ramps, gain: { value: 1, setValueAtTime: record, linearRampToValueAtTime: record }, connect: vi.fn((node: unknown) => node) };
};

const fakeSource = () => {
  const source = {
    buffer: null as unknown, onended: null as (() => void) | null, output: null as ReturnType<typeof fakeGain> | null,
    connect: (node: ReturnType<typeof fakeGain>) => source.output = node,
    start: vi.fn(), stop: vi.fn(),
  };
  return source;
};

/** Decodes a silent mono recording and, like a browser, detaches the bytes. */
export class FakeOfflineAudioContext {
  async decodeAudioData(bytes: ArrayBuffer) {
    structuredClone(bytes, { transfer: [bytes] });
    return { numberOfChannels: 1, getChannelData: () => new Float32Array(1) };
  }
}

/** Audio clock that only moves on request, and the sources that were started on it. */
export class FakeAudioContext {
  static latest: FakeAudioContext;
  currentTime = 0;
  readonly sampleRate = 1000;
  readonly destination = {};
  readonly sources: ReturnType<typeof fakeSource>[] = [];
  readonly resume = vi.fn(async () => {});
  readonly suspend = vi.fn(async () => {});
  readonly close = vi.fn(async () => {});

  constructor() { FakeAudioContext.latest = this; }

  /** The bytes of a test recording hold its length in seconds. */
  async decodeAudioData(bytes: ArrayBuffer) { return { duration: new Uint8Array(bytes)[0], bytes }; }

  createGain() { return fakeGain(); }

  createBuffer(_channels: number, length: number, rate: number) {
    const samples = new Float32Array(length);
    return { duration: length / rate, getChannelData: () => samples };
  }

  createBufferSource() {
    const source = fakeSource();
    this.sources.push(source);
    return source;
  }
}

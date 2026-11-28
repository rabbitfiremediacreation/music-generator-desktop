import { vi } from "vitest";

/** A recording stand-in for the Web Audio nodes an A/B audition loop creates. */
export function mockAudioContext() {
  const source = () => ({ start: vi.fn(), stop: vi.fn(), connect: vi.fn(), disconnect: vi.fn(), buffer: undefined as unknown, loop: false });
  const gain = () => ({ gain: { value: 0, setTargetAtTime: vi.fn() }, connect: vi.fn(), disconnect: vi.fn() });
  const sources: ReturnType<typeof source>[] = [];
  const gains: ReturnType<typeof gain>[] = [];
  const buffers: Float32Array[][] = [];
  const close = vi.fn().mockResolvedValue(undefined);
  const clock = { now: 1 };
  class Context {
    get currentTime() { return clock.now; }
    destination = {};
    resume = vi.fn().mockResolvedValue(undefined);
    close = close;
    createBuffer(channels: number, frames: number, rate: number) {
      const data = Array.from({ length: channels }, () => new Float32Array(frames));
      buffers.push(data);
      return { getChannelData: (channel: number) => data[channel], duration: frames / rate };
    }
    createBufferSource() {
      const node = source();
      sources.push(node);
      return node;
    }
    createGain() {
      const node = gain();
      gains.push(node);
      return node;
    }
  }
  vi.stubGlobal("AudioContext", Context);
  return { sources, gains, buffers, close, clock };
}

/** Interleaved before/after float32 stereo frames, as the audition commands return them. */
export function pairedFrames(frames: number, sample = (frame: number, channel: number) => frame * 4 + channel) {
  const bytes = new ArrayBuffer(16 * frames);
  const data = new DataView(bytes);
  for (let frame = 0; frame < frames; frame++) {
    for (let channel = 0; channel < 4; channel++) data.setFloat32((frame * 4 + channel) * 4, sample(frame, channel), true);
  }
  return bytes;
}

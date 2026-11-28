import { stereoEnvelope, type StereoEnvelope } from "./stereo-envelope";
import { readStereoWave, type Pcm } from "./transport-core";

export type DecodeRequest = { frames: number; rate: number } & ({ bytes: ArrayBuffer } | { pcm: Pcm });
export type DecodeResult = { pcm: Pcm; waveform: StereoEnvelope } | { error: string };

self.onmessage = ({ data }: MessageEvent<DecodeRequest>) => {
  try {
    const pcm = "bytes" in data ? readStereoWave(data.bytes, data.frames, data.rate) : data.pcm;
    const waveform = stereoEnvelope(pcm, data.frames);
    const buffers = new Set([pcm.left.buffer, pcm.right.buffer, waveform.left.buffer, waveform.right.buffer]);
    self.postMessage({ pcm, waveform } satisfies DecodeResult, { transfer: [...buffers] });
  } catch (cause) {
    self.postMessage({ error: cause instanceof Error ? cause.message : String(cause) } satisfies DecodeResult);
  }
};

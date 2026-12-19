import { SpectrumCurve } from "slop3.js/audio/spectrum-curve";

export const curvePoints = 192;

const analyzers = new Map<number, SpectrumCurve>();

/**
 * Read the frequency curve around a playback position, from low to high notes and from 0 to 1.
 * The next call reuses the returned array.
 */
export function readCurve(audio: AudioBuffer, seconds: number): Float32Array {
  let analyzer = analyzers.get(audio.sampleRate);
  if (!analyzer) analyzers.set(audio.sampleRate, analyzer = new SpectrumCurve(audio.sampleRate, { points: curvePoints }));
  return analyzer.read(audio.getChannelData(0), seconds);
}

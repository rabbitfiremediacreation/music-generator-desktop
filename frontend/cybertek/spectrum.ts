export const bandCount = 8;

const windowSize = 512;
const lowestHz = 55;
const highestHz = 3200;

/** Goertzel magnitude of one frequency, so that eight bands need no full Fourier transform. */
function magnitude(samples: Float32Array, start: number, hz: number, sampleRate: number): number {
  const coefficient = 2 * Math.cos(2 * Math.PI * hz / sampleRate);
  let previous = 0, beforePrevious = 0;
  for (let index = 0; index < windowSize; index++) {
    const value = samples[start + index] + coefficient * previous - beforePrevious;
    beforePrevious = previous;
    previous = value;
  }
  const power = previous ** 2 + beforePrevious ** 2 - coefficient * previous * beforePrevious;
  return 2 * Math.sqrt(Math.max(0, power)) / windowSize;
}

/**
 * Write the loudness of eight logarithmic bands around a playback position, from 0 to 1.
 * It reads the samples already decoded for the waveform, so the audio output path stays untouched.
 */
export function readSpectrum(audio: AudioBuffer, seconds: number, bands: Float32Array): void {
  const start = Math.floor(seconds * audio.sampleRate) - windowSize / 2;
  if (start < 0 || start + windowSize > audio.length) { bands.fill(0); return; }
  const samples = audio.getChannelData(0);
  for (let band = 0; band < bandCount; band++) {
    const hz = lowestHz * (highestHz / lowestHz) ** (band / (bandCount - 1));
    bands[band] = Math.min(1, Math.sqrt(magnitude(samples, start, hz, audio.sampleRate) * (2 + band)));
  }
}

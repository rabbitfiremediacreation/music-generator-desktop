const size = 1024;
const lowestHz = 45;
const highestHz = 3800;
const quietestDb = -66;
/** Music gets quieter towards high notes. This slope per octave levels the curve, as studio analyzers do. */
const slopeDb = 3;

export const curvePoints = 192;

const hann = Float32Array.from({ length: size }, (_, index) => .5 - .5 * Math.cos(2 * Math.PI * index / size));
const real = new Float32Array(size), imaginary = new Float32Array(size);

/** Radix-2 Fourier transform in place. */
function transform(): void {
  for (let index = 1, mirrored = 0; index < size; index++) {
    let bit = size >> 1;
    for (; mirrored & bit; bit >>= 1) mirrored ^= bit;
    mirrored ^= bit;
    if (index < mirrored) [real[index], real[mirrored]] = [real[mirrored], real[index]];
  }
  for (let length = 2; length <= size; length *= 2) {
    const half = length / 2;
    for (let offset = 0; offset < half; offset++) {
      const angle = -2 * Math.PI * offset / length;
      const cos = Math.cos(angle), sin = Math.sin(angle);
      for (let even = offset; even < size; even += length) {
        const odd = even + half;
        const x = real[odd] * cos - imaginary[odd] * sin, y = real[odd] * sin + imaginary[odd] * cos;
        real[odd] = real[even] - x;
        imaginary[odd] = imaginary[even] - y;
        real[even] += x;
        imaginary[even] += y;
      }
    }
  }
}

function amplitude(bin: number): number {
  return Math.hypot(real[bin], imaginary[bin]) * 4 / size;
}

/** Loudest amplitude between two positions on the frequency axis. Narrow ranges are interpolated. */
function peak(from: number, to: number): number {
  const lower = Math.floor(from);
  let loudest = amplitude(lower) + (amplitude(lower + 1) - amplitude(lower)) * (from - lower);
  for (let bin = lower + 1; bin <= to; bin++) loudest = Math.max(loudest, amplitude(bin));
  return loudest;
}

/** Write the frequency curve around a playback position, from low to high notes and from 0 to 1. */
export function readCurve(audio: AudioBuffer, seconds: number, curve: Float32Array): void {
  const start = Math.floor(seconds * audio.sampleRate) - size / 2;
  if (start < 0 || start + size > audio.length) { curve.fill(0); return; }
  const samples = audio.getChannelData(0);
  for (let index = 0; index < size; index++) real[index] = samples[start + index] * hann[index];
  imaginary.fill(0);
  transform();
  const octaves = Math.log2(highestHz / lowestHz);
  const position = (point: number) => lowestHz * 2 ** (octaves * point / curve.length) * size / audio.sampleRate;
  for (let point = 0; point < curve.length; point++) {
    const decibels = 20 * Math.log10(peak(position(point), position(point + 1)) + 1e-9) + slopeDb * octaves * point / curve.length;
    curve[point] = Math.min(1, Math.max(0, 1 - decibels / quietestDb));
  }
}

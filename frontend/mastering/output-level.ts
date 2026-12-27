type Coefficients = readonly [number, number, number, number, number];

export interface OutputSample { buffer: AudioBuffer; time: number; gain: number; loop?: boolean }
export interface OutputLevel { left: number; right: number; loudness: number; integrated?: number | null }
export type PreviewOutput = (() => OutputLevel | OutputSample | null) | null;

function filter([b0, b1, b2, a1, a2]: Coefficients) {
  let z1 = 0, z2 = 0;
  return (input: number) => {
    const output = b0 * input + z1;
    z1 = b1 * input - a1 * output + z2;
    z2 = b2 * input - a2 * output;
    return output;
  };
}

/** The same K-weighting stages as the native mastering loudness measurement. */
function weighting(rate: number) {
  const k = Math.tan(Math.PI * 1681.974450955533 / rate);
  const q = 0.7071752369554196, high = 10 ** (3.999843853973347 / 20);
  const band = high ** 0.4996667741545416, scale = 1 + k / q + k * k;
  const shelf: Coefficients = [
    (high + band * k / q + k * k) / scale, 2 * (k * k - high) / scale,
    (high - band * k / q + k * k) / scale, 2 * (k * k - 1) / scale, (1 - k / q + k * k) / scale,
  ];
  const w = Math.tan(Math.PI * 38.13547087602444 / rate), quality = 0.5003270373238773;
  const divisor = 1 + w / quality + w * w;
  const highPass: Coefficients = [1, -2, 1, 2 * (w * w - 1) / divisor, (1 - w / quality + w * w) / divisor];
  return [shelf, highPass] as const;
}

/** A stateful K-weighting filter for one channel. */
export function kWeight(rate: number) {
  const [shelf, highPass] = weighting(rate).map(filter);
  return (value: number) => highPass(shelf(value));
}

/** Stereo sample peaks and ungated momentary LUFS over the last 400 ms, before monitor volume. */
export function measureOutput({ buffer, time, gain, loop }: OutputSample): OutputLevel | null {
  const rate = buffer.sampleRate;
  if (!rate || !buffer.numberOfChannels || !buffer.length) return null;
  const frame = Math.max(0, Math.ceil(time * rate));
  const end = loop ? frame : Math.min(buffer.length, frame);
  const window = Math.round(.4 * rate), first = Math.max(0, end - window);
  const warmup = Math.max(0, first - Math.round(.1 * rate));
  const peakStart = Math.max(first, end - Math.round(.08 * rate));
  const peaks = [0, 0];
  let power = 0;
  for (let channel = 0; channel < Math.min(buffer.numberOfChannels, 2); channel++) {
    const weight = kWeight(rate);
    const samples = buffer.getChannelData(channel);
    for (let frame = warmup; frame < end; frame++) {
      const sample = samples[loop ? frame % buffer.length : frame] * gain;
      const weighted = weight(sample);
      if (frame >= first) power += weighted * weighted;
      if (frame >= peakStart) peaks[channel] = Math.max(peaks[channel], Math.abs(sample));
    }
  }
  return {
    left: peaks[0], right: buffer.numberOfChannels === 1 ? peaks[0] : peaks[1],
    loudness: power ? -0.691 + 10 * Math.log10(power / window) : -Infinity,
  };
}

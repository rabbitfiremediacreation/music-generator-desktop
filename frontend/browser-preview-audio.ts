/** A quiet four-bar loop for testing playback and seeking without any files or models. */
export function previewAudio(seconds: number) {
  const rate = 48000, frames = seconds * rate;
  const wave = new ArrayBuffer(44 + frames * 4), header = new DataView(wave);
  const tag = (at: number, value: string) => new Uint8Array(wave, at, 4).set(new TextEncoder().encode(value));
  tag(0, "RIFF");
  header.setUint32(4, wave.byteLength - 8, true);
  tag(8, "WAVE");
  tag(12, "fmt ");
  header.setUint32(16, 16, true);
  header.setUint16(20, 1, true);
  header.setUint16(22, 2, true);
  header.setUint32(24, rate, true);
  header.setUint32(28, rate * 4, true);
  header.setUint16(32, 4, true);
  header.setUint16(34, 16, true);
  tag(36, "data");
  header.setUint32(40, wave.byteLength - 44, true);
  const notes = [262, 330, 392, 330, 220, 262, 330, 262, 175, 220, 262, 220, 196, 247, 294, 247];
  const samples = new Int16Array(wave, 44);
  for (let frame = 0; frame < Math.min(frames, 8 * rate); frame++) {
    const beat = Math.floor(frame * 2 / rate), t = frame / rate - beat / 2;
    const gain = Math.min(t * 80, 1) * Math.exp(-7 * t) * (1 - 2 * t);
    const tone = Math.sin(2 * Math.PI * notes[beat] * t);
    samples[2 * frame] = samples[2 * frame + 1] = (beat % 4 ? 1700 : 2800) * gain * tone;
  }
  for (let offset = 16 * rate; offset < samples.length; offset += 16 * rate) {
    samples.copyWithin(offset, 0, 16 * rate);
  }
  return wave;
}

/** The answer of a master preview: the sample rate, then the loop and a denser copy as paired float32 stereo frames. */
export function previewPassage(seconds: number) {
  const rate = 48000, samples = new Int16Array(previewAudio(seconds), 44);
  const bytes = new ArrayBuffer(4 + samples.length * 8), view = new DataView(bytes), frames = new Float32Array(bytes, 4);
  view.setUint32(0, rate, true);
  samples.forEach((sample, index) => {
    const frame = Math.floor(index / 2), channel = index % 2, value = sample / 32768;
    frames[frame * 4 + channel] = value;
    frames[frame * 4 + 2 + channel] = Math.tanh(4 * value) / 2;
  });
  return bytes;
}

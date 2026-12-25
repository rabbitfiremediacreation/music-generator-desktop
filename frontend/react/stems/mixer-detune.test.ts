import { expect, it } from "vitest";
import { defaultTrack, type StemMix } from "../../stems";
import parity from "./mixer-detune-parity.json";
import { StemTransport, type Pcm } from "./transport-core";

const rate = 44100;
const frames = 2 * rate;

const signal = (sample: (seconds: number, frame: number) => number, length = frames) =>
  Float32Array.from({ length }, (_, frame) => sample(frame / rate, frame));
const sine = (hz: number, seconds: number) => Math.sin(2 * Math.PI * hz * seconds);

/** Two different notes on the two sides. The export test builds the same signal. */
const voice: Pcm = {
  left: signal(seconds => .4 * sine(220, seconds) + .2 * sine(660, seconds)),
  right: signal(seconds => .3 * sine(330, seconds) + .1 * sine(1980, seconds)),
};

function player(source: Pcm, detune_cents?: number, outputRate = rate, other?: Pcm) {
  const length = source.left.length;
  const graph = new StemTransport(rate, length, outputRate);
  const mix: StemMix = { master_db: 0, first: 0, end: length, looping: false,
    tracks: [{ ...defaultTrack("vocals"), detune_cents }, ...(other ? [defaultTrack("drums")] : [])] };
  graph.receive({ type: "audio", asset: "vocals", pcm: source });
  if (other) graph.receive({ type: "audio", asset: "drums", pcm: other });
  graph.receive({ type: "mix", mix });
  graph.receive({ type: "play", playing: true });
  const render = (count: number) => {
    const left = new Float32Array(count), right = new Float32Array(count);
    const position = graph.render(left, right);
    return { left, right, position };
  };
  const detune = (cents?: number) => graph.receive({ type: "mix", mix: { ...mix, tracks: [{ ...mix.tracks[0], detune_cents: cents }] } });
  return { render, detune };
}

/** How strongly a tone sounds in the signal. */
function level(values: Float32Array, hz: number, sampleRate = rate) {
  let real = 0, imaginary = 0;
  values.forEach((value, frame) => {
    const phase = 2 * Math.PI * hz * frame / sampleRate;
    const window = 1 - Math.cos(2 * Math.PI * frame / values.length);
    real += value * window * Math.cos(phase);
    imaginary += value * window * Math.sin(phase);
  });
  return 2 * Math.hypot(real, imaginary) / values.length;
}

/** The loudest pitch around a tone, in cents from it. */
function pitch(values: Float32Array, hz: number, sampleRate = rate) {
  let best = 0, loudest = 0;
  for (let step = -130; step <= 130; step += 2) {
    const loudness = level(values, hz * 2 ** (step / 1200), sampleRate);
    if (loudness > loudest) { loudest = loudness; best = step; }
  }
  return best;
}

it("leaves a track without detuning bit-exact and ends together with it", () => {
  for (const neutral of [undefined, 0]) {
    const { left, right } = player(voice, neutral).render(frames);
    expect(left).toEqual(voice.left);
    expect(right).toEqual(voice.right);
  }
  const { render } = player(voice, 100);
  expect(render(frames).position).toMatchObject({ frame: frames, playing: true });
  const after = render(128);
  expect(after.position.playing).toBe(false);
  expect(after.left).toEqual(new Float32Array(128));
});

it.each([-100, -20, 20, 100])("shifts a tone by %i cents at any device rate", amount => {
  const tone = signal(seconds => .5 * sine(440, seconds));
  for (const outputRate of [rate, 48000]) {
    const { left } = player({ left: tone, right: tone }, amount, outputRate).render(2 * outputRate);
    expect(pitch(left, 440, outputRate)).toBe(amount);
    expect(level(left, 440 * 2 ** (amount / 1200), outputRate)).toBeCloseTo(.5, 1);
  }
});

it.each([-100, 100])("keeps every note within 13 ms of its place at %i cents", amount => {
  const spacing = 11025, length = 2000;
  const notes = signal((seconds, frame) => frame % spacing < length ? .5 * sine(300, seconds) : 0);
  const { left } = player({ left: notes, right: notes }, amount).render(frames);
  const starts = Array.from(left.keys()).filter(frame =>
    Math.abs(left[frame]) > .05 && left.slice(Math.max(0, frame - 600), frame).every(sample => Math.abs(sample) <= .05));
  expect(starts).toHaveLength(8);
  starts.forEach((start, note) => expect(Math.abs(start - note * spacing)).toBeLessThan(.013 * rate));
});

it("matches the export and leaves the other tracks alone", () => {
  const { left, right } = player(voice, parity.detune_cents).render(frames);
  for (const [frame, [l, r]] of Object.entries(parity.samples)) {
    expect(left[Number(frame)]).toBeCloseTo(l, 6);
    expect(right[Number(frame)]).toBeCloseTo(r, 6);
  }
  const silence = { left: new Float32Array(frames), right: new Float32Array(frames) };
  expect(player(silence, 100, rate, voice).render(frames).left).toEqual(voice.left);
});

it("changes during playback without a click and returns to the exact source", () => {
  const { render, detune } = player(voice);
  const greatestStep = (values: Float32Array) => values.slice(1).reduce((most, value, index) => Math.max(most, Math.abs(value - values[index])), 0);
  const limit = 1.2 * greatestStep(voice.left);
  let last = render(4410).left;
  for (const amount of [100, -100, 35, undefined]) {
    detune(amount);
    const { left } = render(17640);
    expect(greatestStep(Float32Array.of(last.at(-1)!, ...left))).toBeLessThan(limit);
    last = left;
  }
  const { left, position } = render(4410);
  expect(left).toEqual(voice.left.slice(position.frame - 4410, position.frame));
});

import { expect, it } from "vitest";
import { defaultTrack, type MaximizerMode, type StemMix } from "../../stems";
import parity from "./mixer-maximizer-parity.json";
import { StemTransport, type Pcm } from "./transport-core";

const rate = 44100;
const frames = 16000;
/** The player holds back every algorithm as long as the slowest one. */
const latency = Math.max(...parity.map(reference => reference.latency));

/** Kicks with a melody and cymbals on top. The export test builds the same signal. */
function music(): Pcm {
  const tone = (hz: number, frame: number) => Math.sin(2 * Math.PI * hz * frame / rate);
  const kick = (frame: number) => tone(55, frame) * Math.exp(-(frame % 5000) / 900);
  const signal = (sample: (frame: number) => number) => Float32Array.from({ length: frames }, (_, frame) => sample(frame));
  return {
    left: signal(frame => .7 * kick(frame) + .3 * tone(900, frame) + .2 * tone(7000, frame)),
    right: signal(frame => .7 * kick(frame) + .4 * tone(600, frame)),
  };
}

function player(mode: MaximizerMode, gain_db = 6, looping = false, source = music()) {
  const graph = new StemTransport(rate, frames);
  const mix: StemMix = { tracks: [defaultTrack("vocals")], master_db: 0, first: 0, end: frames, looping, master_maximizer: { mode, gain_db } };
  for (const asset of ["vocals", "original"]) graph.receive({ type: "audio", asset, pcm: source });
  graph.receive({ type: "mix", mix });
  graph.receive({ type: "play", playing: true });
  const render = (length: number) => {
    const left = new Float32Array(length), right = new Float32Array(length);
    return { left, right, position: graph.render(left, right) };
  };
  return { graph, mix, source, render };
}

const greatestStep = (signal: Float32Array) => signal.slice(1).reduce((most, sample, index) => Math.max(most, Math.abs(sample - signal[index])), 0);

it.each(parity)("matches the export with the $mode maximizer", ({ mode, samples }) => {
  const { left, right, position } = player(mode as MaximizerMode).render(frames);
  for (const [frame, [l, r]] of Object.entries(samples)) {
    expect(left[Number(frame) + latency]).toBeCloseTo(l, 5);
    expect(right[Number(frame) + latency]).toBeCloseTo(r, 5);
  }
  expect(position.master).toBeLessThan(.891);
  expect(position.masterReduction).toBeGreaterThan(1);
});

it.each(parity)("keeps the original aligned with the $mode maximizer and carries its delay across a loop", ({ mode }) => {
  const { graph, render, source } = player(mode as MaximizerMode, 0, true);
  graph.receive({ type: "compare", original: true });
  render(frames);
  const original = render(1000).left;
  expect(original.slice(0, latency)).toEqual(source.left.slice(frames - latency));
  expect(original.slice(latency)).toEqual(source.left.slice(0, 1000 - latency));
});

it("changes the algorithm during playback without a gap or a click", () => {
  const tone = Float32Array.from({ length: frames }, (_, frame) => .5 * Math.sin(2 * Math.PI * 500 * frame / rate));
  const { graph, mix, render } = player("off", 0, false, { left: tone, right: tone });
  let last = render(4000).left, greatest = greatestStep(last);
  for (const mode of ["adaptive", "clip", "bands", "off"] as const) {
    graph.receive({ type: "mix", mix: { ...mix, master_maximizer: { mode, gain_db: 0 } } });
    const next = render(2000).left;
    expect(Math.abs(next[0] - last[last.length - 1])).toBeLessThan(greatest * 1.2);
    expect(greatestStep(next)).toBeLessThan(greatest * 1.2);
    expect(Math.max(...next.slice(0, 600).map(Math.abs))).toBeGreaterThan(.2);
    [last, greatest] = [next, Math.max(greatest, greatestStep(next))];
  }
});

it.each([false, true])("plays on without any loss when the algorithm changes, comparing with the original: %s", original => {
  const { graph, mix, source, render } = player("off", 0);
  graph.receive({ type: "compare", original });
  for (const pcm of [source.left, source.right]) pcm.forEach((sample, frame) => { pcm[frame] = sample * .4; });
  const played = [render(3000).left];
  for (const mode of ["adaptive", "clip", "bands", "off", "adaptive"] as const) {
    graph.receive({ type: "mix", mix: { ...mix, master_maximizer: { mode, gain_db: 0 } } });
    played.push(render(2000).left);
  }
  const heard = played.flatMap(part => [...part]), start = original ? 2000 : 0;
  const furthest = heard.slice(start).reduce((most, sample, index) => Math.max(most, Math.abs(sample - source.left[start + index])), 0);
  expect(furthest).toBeLessThan(1e-5);
});

it.each(["off", "adaptive", "clip", "bands"] as const)("plays up to the last frame without a loop with the maximizer on %s", mode => {
  for (const original of [false, true]) {
    const { graph, render, source } = player(mode, 0);
    for (const pcm of [source.left, source.right]) { pcm.fill(0); pcm[frames - 400] = pcm[frames - 1] = .5; }
    graph.receive({ type: "compare", original });
    const { left, position } = render(frames + 2 * latency), delay = mode === "off" ? 0 : latency;
    expect(left[frames - 400 + delay]).toBeCloseTo(.5, 5);
    expect(left[frames - 1 + delay]).toBeCloseTo(.5, 5);
    expect(left.slice(frames + delay).every(sample => sample === 0)).toBe(true);
    expect(position).toMatchObject({ playing: false, frame: frames });
  }
});

it("keeps quiet about what follows the selected range, and stays at its end when the mix changes there", () => {
  const { graph, mix, render } = player("adaptive", 0), end = 8000;
  graph.receive({ type: "mix", mix: { ...mix, end } });
  render(end + 100);
  graph.receive({ type: "mix", mix: { ...mix, end, master_db: -1 } });
  const { position } = render(2 * latency);
  expect(position).toMatchObject({ playing: false, frame: end, stereo: [[0, 0]] });
});

it("starts without sound from another position after a jump", () => {
  const { graph, render, source } = player("adaptive", 0);
  render(3000);
  graph.receive({ type: "seek", frame: 9000 });
  const { left } = render(1000);
  expect(left.slice(0, latency).every(sample => sample === 0)).toBe(true);
  expect(left[latency + 100]).toBeCloseTo(source.left[9100], 3);
});

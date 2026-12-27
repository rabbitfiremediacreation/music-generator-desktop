import { expect, it } from "vitest";
import { defaultMasterOptions, type MasterTrackSettings } from "../types";
import { BusMeter } from "./meter";
import { HEADER, insertDelay, type InsertBlock } from "./insert";
import { MasterProcessor } from "./processor";
import type { LiveSettings } from "./types";

const rate = 48000;
const flat: MasterTrackSettings = {
  equalizer: { low: { frequency: 90, gain: 0 }, mid: { frequency: 400, gain: 0 }, high: { frequency: 8000, gain: 0 } },
  compressor: { ratio: 1, attack_ms: 10, release_ms: 100, threshold: 4 },
};
const settings: LiveSettings = {
  plan: { balance: [0, 0, 0, 0], ratio: 1, threshold: -20, width: 0, gain: 0, ceiling: -1.2, impact: { attack: 0, sustain: 0 }, exciter: 0 },
  recordings: { loudness: -22, start: 0, seconds: 20, end: 20, tracks: { vocals: -22 } },
  options: { ...defaultMasterOptions, spectral: "off", low_end: 0 },
  proposal: { vocals: flat }, original: false, matchLoudness: false,
};

/** Repeated 400 Hz test tone. Return the RMS after the filters, fades and limiter have settled. */
function render(processor: MasterProcessor, config: LiveSettings, scale = .1) {
  processor.configure(config);
  const tone = Float32Array.from({ length: rate / 4 }, (_, i) => scale * Math.sin(2 * Math.PI * 400 * i / rate));
  const left = new Float32Array(tone.length), right = left.slice();
  const meters = processor.render([[tone, tone], [tone, tone]], left, right)!;
  const power = left.slice(-4800).reduce((sum, value) => sum + value * value, 0) / 4800;
  return { meters, rms: Math.sqrt(power), samples: left };
}

it("adds just the changes of each stem and keeps dry and wet on the same clock", () => {
  const processor = new MasterProcessor(rate);
  const flat = render(processor, settings);
  expect(flat.rms).toBeCloseTo(.1 / Math.SQRT2, 5);
  const boosted = { ...settings, options: { ...settings.options, mix: { ...settings.options.mix, vocals: 3 } } };
  const louder = render(processor, boosted);
  expect(20 * Math.log10(louder.rms / flat.rms)).toBeCloseTo(3, 3);
  expect(louder.meters.peaks[0]).toBeCloseTo(.1 * 10 ** (3 / 20), 4);
  const original = render(processor, { ...boosted, original: true });
  expect(original.samples.slice(-480)).toEqual(flat.samples.slice(-480));
  const stereo = render(processor, { ...boosted, options: { ...boosted.options, tracks: false } });
  expect(stereo.rms).toBeCloseTo(flat.rms, 5);
  expect(stereo.meters.peaks).toEqual([]);
});

it.each([6, -6])("matches both ways at %i dB without boosting either version or losing the original gain", gain => {
  const processor = new MasterProcessor(rate);
  const config = { ...settings, plan: { ...settings.plan, gain } };
  const matched = { ...config, matchLoudness: true };
  const master = render(processor, config);
  const original = render(processor, { ...config, original: true });
  const quieter = Math.min(original.rms, master.rms);
  expect(20 * Math.log10(master.rms / original.rms)).toBeCloseTo(gain, 2);
  expect(render(processor, matched).rms).toBeCloseTo(quieter, 3);
  expect(render(processor, { ...matched, original: true }).rms).toBeCloseTo(quieter, 3);
  expect(render(processor, config).rms).toBeCloseTo(master.rms, 3);
});

it("routes the moving mix through one insert and keeps dry A/B aligned in a loop", () => {
  const packets: InsertBlock[] = [];
  const processor = new MasterProcessor(rate, packet => {
    if ("late" in packet) return;
    packets.push(packet);
    const audio = new Float32Array(packet.audio, HEADER).map(sample => sample * .25);
    processor.command({ ...packet, audio: audio.buffer });
  });
  const route = { request: 17, latency: 0 };
  processor.configure(settings);
  processor.command({ insert: route });
  const input = Float32Array.from({ length: 24000 }, (_, i) => .1 * Math.sin(2 * Math.PI * 301 * i / rate));
  const left = input.slice(), right = input.slice();
  processor.command({ transport: { at: 100, offset: 91000, loopStart: 90000, loopEnd: 94096 } });
  processor.render([[input, input]], left, right, 100);
  const lag = insertDelay(rate, route) + processor.delay;
  expect(left.at(-1)).toBeCloseTo(input.at(-1 - lag)! * .25, 5);
  const secondPass = packets.find(packet => packet.frame === 4096)!;
  expect(new DataView(secondPass.audio).getUint32(8, true)).toBe(91000);
  processor.configure({ ...settings, original: true });
  processor.render([[input, input]], left, right, 24100);
  expect(left.at(-1)).toBeCloseTo(input.at(-1 - lag)!, 5);
  processor.configure({ ...settings, original: true, matchLoudness: true });
  processor.render([[input, input]], left, right, 48100);
  expect(left.at(-1)).toBeCloseTo(input.at(-1 - lag)! * .25, 5);
  processor.configure({ ...settings, matchLoudness: true });
  processor.render([[input, input]], left, right, 72100);
  expect(left.at(-1)).toBeCloseTo(input.at(-1 - lag)! * .25, 5);
  expect(packets.filter(p => new DataView(p.audio).getUint8(12))).toHaveLength(1);
  processor.command({ transport: { at: 96100, offset: 0, loopStart: 0, loopEnd: 0 } });
  processor.render([[input, input]], left, right, 96100);
  expect(left.slice(0, lag).every(value => !value)).toBe(true);
  expect(packets.at(-1)?.epoch).not.toBe(packets[0].epoch);
});

it("retunes the mid band, compressor and output level in place", () => {
  const processor = new MasterProcessor(rate);
  const base = render(processor, settings);
  const change = (vocals: MasterTrackSettings) => render(processor, {
    ...settings, options: { ...settings.options, treatment: { vocals } },
  });
  const eq = change({ ...flat, equalizer: { ...flat.equalizer, mid: { frequency: 400, gain: -6 } } });
  expect(20 * Math.log10(eq.rms / base.rms)).toBeCloseTo(-6, 2);
  const comp = change({ ...flat, compressor: { ...flat.compressor, threshold: 0, ratio: 4, attack_ms: 1 } });
  expect(comp.rms).toBeLessThan(base.rms * .95);
  // Allow the previous compression envelope to return to unity over several release times.
  render(processor, settings);
  render(processor, settings);
  const raised = render(processor, { ...settings, plan: { ...settings.plan, gain: 3 } });
  expect(20 * Math.log10(raised.rms / base.rms)).toBeCloseTo(3, 1);
});

it("keeps a steady delay and finite levels over live maximizer changes", () => {
  const processor = new MasterProcessor(rate);
  const reference = render(processor, { ...settings, original: true });
  for (const maximizer of ["clip", "adaptive", "bands", "off"] as const) {
    const options = { ...settings.options, maximizer };
    const dry = render(processor, { ...settings, options, original: true });
    expect(dry.samples.slice(-480)).toEqual(reference.samples.slice(-480));
    const processed = render(processor, { ...settings, options, plan: { ...settings.plan, gain: 10 } }, .9);
    expect(processed.samples.every(Number.isFinite)).toBe(true);
    expect(Math.max(...processed.samples.slice(-4800))).toBeLessThan(.92);
  }
});

it("adds the harmonics of the exciter to the master alone and leaves the original on its clock", () => {
  const processor = new MasterProcessor(rate);
  const noise = Float32Array.from({ length: rate / 2 }, (_, i) => .1 * Math.sin(i * i % 1013));
  const listen = (exciter: number, original: boolean) => {
    processor.configure({ ...settings, plan: { ...settings.plan, exciter }, original });
    const left = new Float32Array(noise.length);
    processor.render([[noise, noise]], left, left.slice());
    return left.slice(-4800);
  };
  const dry = listen(0, true), flat = listen(0, false), excited = listen(6, false);
  expect(dry.at(-1)).toBeCloseTo(noise.at(-1 - processor.delay)!, 6);
  const distance = (sound: Float32Array) => Math.max(...sound.map((value, i) => Math.abs(value - flat[i])));
  expect(distance(excited)).toBeGreaterThan(.01);
  expect(listen(6, true)).toEqual(dry);
  listen(0, false);
  expect(distance(listen(0, false))).toBeLessThan(1e-6);
});

it("measures the current signal before the listener volume, gating silence in LUFS-I", () => {
  const meter = new BusMeter(rate);
  for (let frame = 0; frame < 2 * rate; frame++) {
    const signal = .1 * Math.sin(2 * Math.PI * 1000 * frame / rate);
    meter.add(signal, signal / 2);
  }
  const level = meter.read();
  expect(level.left).toBeCloseTo(.1, 5);
  expect(level.right).toBeCloseTo(.05, 5);
  expect(level.integrated).toBeCloseTo(-22, 0);
  expect(level.loudness).toBeCloseTo(level.integrated!, 2);
  for (let frame = 0; frame < 2 * rate; frame++) meter.add(0, 0);
  const silence = meter.read();
  expect(silence.loudness).toBeLessThan(-70);
  expect(silence.integrated).toBeCloseTo(-22, 0);
  meter.reset();
  expect(meter.read().integrated).toBeNull();
});

/** A steady signal at level .1 that is played from 18 s, the song ends at 20 s. Every sample is the gain of the master. */
function ending(fade_out: number | undefined, change: Partial<LiveSettings> = {}, loop = [0, 0]) {
  const processor = new MasterProcessor(rate), lag = processor.delay;
  processor.configure({ ...settings, options: { ...settings.options, tracks: false, fade_out }, ...change });
  const input = new Float32Array(rate * 2 + lag).fill(.1), left = input.slice(), right = input.slice();
  processor.command({ transport: { at: 0, offset: 18 * rate, loopStart: loop[0] * rate, loopEnd: loop[1] * rate } });
  processor.render([[input, input]], left, right);
  return left.slice(lag).map(value => value / .1);
}

it("fades the end of the song live on the curve of the master", () => {
  const gains = ending(1.5), plain = ending(undefined);
  for (const [time, gain] of [[.4, 1], [1.25, .5], [1.625, Math.sin(Math.PI / 8) ** 2], [1.99, 0]]) {
    const at = Math.round(time * rate);
    expect(gains[at] / plain[at], `${time} s`).toBeCloseTo(gain, 2);
  }
});

it("fades neither the original nor the start of the next loop", () => {
  const original = ending(1.5, { original: true });
  expect(original.at(-1)).toBeCloseTo(1, 5);
  const looped = ending(1.5, {}, [17, 19.5]);
  expect(looped[Math.round(1.49 * rate)]).toBeLessThan(.3);
  expect(looped[Math.round(1.55 * rate)]).toBeCloseTo(1, 2);
});

it("keeps the gain at the end of the song until a new position is heard", () => {
  const processor = new MasterProcessor(rate), lag = processor.delay;
  processor.configure({ ...settings, options: { ...settings.options, tracks: false, fade_out: 2 } });
  const input = new Float32Array(rate).fill(.1), left = input.slice(), right = input.slice();
  processor.command({ transport: { at: 0, offset: 19 * rate, loopStart: 0, loopEnd: 0 } });
  processor.render([[input, input]], left, right);
  processor.command({ transport: { at: rate + 960, offset: 0, loopStart: 0, loopEnd: 0 } });
  processor.render([[input, input]], left, right, rate);
  expect(Math.max(...left.slice(480, 960 + lag))).toBeLessThan(.001);
  expect(left.at(-1)).toBeCloseTo(.1, 4);
});

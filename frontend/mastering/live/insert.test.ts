import { expect, it, vi } from "vitest";
import { InsertBridge } from "./bridge";
import { HEADER, InsertBuffer, insertDelay, type InsertBlock, type InsertCommand } from "./insert";

const rate = 48000, size = 512, spec = { request: 1754321000000, latency: 1234 };
const delay = insertDelay(rate, spec);

it.each([44100, 48000, 88200, 96000, 176400, 192000])("keeps the transport delay between 42 and 47 ms at %i Hz", rate => {
  const seconds = (insertDelay(rate, spec) - spec.latency) / rate;
  expect(seconds).toBeGreaterThan(.042);
  expect(seconds).toBeLessThan(.047);
});

/** As in the native Delayed Gain test plug-in, each channel has 1234 frames of history. */
function delayedGain() {
  const ring = new Float32Array(2 * spec.latency);
  let frame = 0;
  return (block: InsertBlock) => {
    const input = new Float32Array(block.audio, HEADER);
    const result = new Float32Array(input.length);
    for (let i = 0; i < size; i++) {
      for (let channel = 0; channel < 2; channel++) {
        const at = (frame % spec.latency) * 2 + channel;
        result[i + channel * size] = ring[at] * .25;
        ring[at] = input[i + channel * size];
      }
      frame++;
    }
    return { ...block, audio: result.buffer };
  };
}

it("delays both A/B paths by the transport plus the exact reported latency", () => {
  const process = delayedGain(), packets: InsertBlock[] = [], late: boolean[] = [];
  const buffer = new InsertBuffer(rate, spec, 1, block => {
    if ("late" in block) late.push(block.late);
    else {
      packets.push(block);
      buffer.receive(process(block));
    }
  });
  const mix = new Float64Array(2), dry = mix.slice();
  for (let frame = 0; frame < 14000; frame++) {
    dry[0] = frame;
    dry[1] = -frame;
    mix[0] = 2 * frame;
    mix[1] = 3 * frame;
    buffer.process(mix, dry, frame + 420);
    if (frame % 23) continue;
    const source = Math.max(0, frame - delay);
    expect(dry[0]).toBe(source);
    expect(dry[1]).toBe(0 - source);
    expect(mix[0]).toBe(.5 * source);
    expect(mix[1]).toBe(.75 * source);
  }
  expect(late).toEqual([]);
  const header = (i: number) => new DataView(packets[i].audio);
  expect(header(0).getBigUint64(0, true)).toBe(BigInt(spec.request));
  expect(header(0).getUint8(12)).toBe(1);
  expect(header(1).getUint8(12)).toBe(0);
  expect(header(3).getUint32(8, true)).toBe(420 + 3 * size);
});

it("bounds a stalled host, falls back to the aligned mix and expires stale answers", () => {
  const packets: InsertBlock[] = [], late: boolean[] = [];
  const buffer = new InsertBuffer(rate, { ...spec, latency: 0 }, 3, block => {
    if ("late" in block) late.push(block.late);
    else packets.push(block);
  });
  const mix = new Float64Array(2), dry = mix.slice();
  const play = (frames: number) => {
    for (let i = 0; i < frames; i++) {
      mix.fill(.25);
      dry.fill(.5);
      buffer.process(mix, dry, i);
    }
  };
  play(12 * size);
  expect(packets).toHaveLength(4);
  expect(late).toEqual([true]);
  expect(Array.from(mix)).toEqual([.25, .25]);
  expect(Array.from(dry)).toEqual([.5, .5]);
  const answer = (block: InsertBlock) => ({ ...block, audio: new Float32Array(2 * size).fill(.125).buffer });
  packets.splice(0).forEach(packet => buffer.receive(answer(packet)));
  for (let i = 0; i < 7; i++) {
    play(size);
    const reply = answer(packets.shift()!);
    buffer.receive({ ...reply, epoch: 2, audio: new ArrayBuffer(8 * size) });
    buffer.receive(reply);
    if (!i) expect(mix[0]).toBe(.25);
  }
  expect(late).toEqual([true, false]);
  expect(mix[0]).toBe(.125);
});

it("does not deliver an earlier seek or another instance's audio into a new route", async () => {
  const sent: InsertCommand[] = [];
  const bridge = new InsertBridge(rate, command => sent.push(command));
  let resolve!: (audio: ArrayBuffer) => void;
  const result = new Promise<ArrayBuffer>(done => { resolve = done; });
  const route = { ...spec, late: vi.fn(), fail: vi.fn(), process: vi.fn(() => result) };
  bridge.connect(route);
  const old = { request: spec.request, epoch: 1, frame: 0, audio: new ArrayBuffer(1024) };
  bridge.receive(old);
  await Promise.resolve();
  bridge.receive({ ...old, frame: size });
  bridge.receive({ ...old, epoch: 2 });
  resolve(new ArrayBuffer(1024));
  await vi.waitFor(() => expect(sent).toHaveLength(2));
  expect(sent[1]).toMatchObject({ epoch: 2, frame: 0 });
  expect(route.process).toHaveBeenCalledTimes(2);
  bridge.connect();
  bridge.receive(old);
  await Promise.resolve();
  expect(route.process).toHaveBeenCalledTimes(2);
});

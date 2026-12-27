import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong } from "../flash/test-support";
import { Deck } from "./deck";
import { FakeAudioContext } from "./fake-audio";
import type { SongVersion } from "./playback";
import { defaultMasterOptions } from "./types";

const result = { options: defaultMasterOptions, way: "stereo", loudness_before: -20, loudness_after: -14 } as const;
const mastered = flashSong({ master_active: true, master: { id: "m", options: defaultMasterOptions, status: "done", error: null, finished_at: "1", result } });
const original = { ...mastered, master_active: false };
const read = vi.fn<(version: SongVersion) => Promise<ArrayBuffer>>();
const recording = (seconds: number) => new Uint8Array([seconds]).buffer;

beforeEach(() => { vi.stubGlobal("AudioContext", FakeAudioContext); read.mockReset().mockImplementation(async () => recording(10)); });
afterEach(() => vi.unstubAllGlobals());

async function playing() {
  const deck = new Deck(read), audio = FakeAudioContext.latest;
  await deck.hear(mastered, recording(10));
  await deck.play();
  return { deck, audio };
}

it("fades into the other version at exactly the sample that the first one reaches", async () => {
  const { deck, audio } = await playing();
  audio.currentTime = 4.02;
  await deck.hear(original);
  const [master, next] = audio.sources;
  expect(master.start).toHaveBeenCalledWith(0.02, 0);
  const [at, offset] = next.start.mock.lastCall as [number, number];
  expect(at).toBeCloseTo(4.04);
  expect(offset).toBeCloseTo(4.02);
  expect(master.output!.ramps.at(-1)).toEqual([0, at + 0.012]);
  expect(next.output!.ramps).toEqual([[0, at], [1, at + 0.012]]);
  expect(next.output!.gain.value).toBe(0);
  expect(audio.suspend).not.toHaveBeenCalled();
});

it("keeps the place over many exchanges in quick succession", async () => {
  const { deck, audio } = await playing();
  for (let step = 1; step <= 40; step++) {
    audio.currentTime = step * 0.05;
    await deck.hear(step % 2 ? original : mastered);
  }
  const [at, offset] = audio.sources.at(-1)!.start.mock.lastCall as [number, number];
  expect(at - offset).toBeCloseTo(0.02);
  expect(read).toHaveBeenCalledOnce();
});

it("finishes a fade before the next one begins", async () => {
  const { deck, audio } = await playing();
  audio.currentTime = 1;
  await deck.hear(original);
  await deck.hear(mastered);
  const [first, second] = audio.sources.slice(1).map(source => source.start.mock.lastCall![0] as number);
  expect(second - first).toBeGreaterThan(0.012);
});

it("lowers the louder version and decodes both only once", async () => {
  const { audio } = await playing();
  expect(audio.sources[0].output!.ramps.at(-1)![0]).toBeCloseTo(10 ** (-6 / 20));
  expect(read.mock.calls.map(([version]) => version.master)).toEqual([false]);
});

it("lets the last choice win while a recording still loads", async () => {
  let finish = (_: ArrayBuffer) => {};
  read.mockReturnValue(new Promise(resolve => { finish = resolve; }));
  const { deck, audio } = await playing();
  const late = deck.hear(original);
  expect(await deck.hear(mastered)).toBe(true);
  finish(recording(10));
  expect(await late).toBe(false);
  expect(audio.sources.length).toBe(1);
});

it("exchanges silently during a pause and continues from there", async () => {
  const { deck, audio } = await playing();
  audio.currentTime = 3.02;
  deck.pause();
  await deck.hear(original);
  expect(audio.sources.length).toBe(1);
  expect(deck.currentTime).toBeCloseTo(3);
  await deck.play();
  expect(audio.sources[1].start).toHaveBeenCalledWith(3.04, 3);
});

it("reports the end once and starts again from the beginning", async () => {
  const { deck, audio } = await playing(), ended = vi.fn();
  deck.addEventListener("ended", ended);
  audio.currentTime = 10.02;
  audio.sources[0].onended!();
  expect(deck.paused && deck.ended).toBe(true);
  await deck.play();
  expect(audio.sources[1].start.mock.lastCall![1]).toBe(0);
  audio.sources[0].onended!();
  expect(ended).toHaveBeenCalledOnce();
});

it("reads a recording again after a failure", async () => {
  read.mockRejectedValueOnce(new Error("unreadable")).mockRejectedValueOnce(new Error("unreadable"));
  const { deck } = await playing();
  await vi.waitFor(() => expect(read).toHaveBeenCalledOnce());
  await expect(deck.hear(original)).rejects.toThrow("unreadable");
  expect(await deck.hear(original)).toBe(true);
});

it("jumps to a position and tells the waveform", async () => {
  const { deck, audio } = await playing(), moved = vi.fn();
  deck.addEventListener("timeupdate", moved);
  audio.currentTime = 2;
  deck.currentTime = 7;
  expect(deck.currentTime).toBe(7);
  expect(audio.sources[1].start).toHaveBeenCalledWith(2.02, 7);
  expect(moved).toHaveBeenCalledOnce();
});

async function monitoring() {
  const { deck, audio } = await playing();
  audio.currentTime = 2.02;
  const recording = await deck.original(mastered);
  const dispose = vi.fn();
  const { close } = deck.monitorThrough({
    buffers: Array(5).fill(recording), inputs: Array(5).fill(audio.destination),
    output: audio.createGain() as unknown as AudioNode, dispose,
  });
  return { deck, audio, close, dispose };
}

it("monitors the original and its four stems together and restores the saved version on exit", async () => {
  const { deck, audio, close, dispose } = await monitoring();
  const live = audio.sources.slice(1);
  expect(live).toHaveLength(5);
  for (const source of live) {
    expect(source.start).toHaveBeenCalledWith(2.04, 2.02);
    expect(source.output!.ramps.at(-1)?.[0]).toBe(1);
  }
  expect(deck.meterSample()).toBeNull();
  audio.currentTime = 3.02;
  close();
  expect(audio.sources.at(-1)?.start).toHaveBeenCalledWith(3.04, 3.02);
  expect(audio.sources.at(-1)?.output!.ramps.at(-1)?.[0]).toBeCloseTo(10 ** (-6 / 20));
  expect(live.every(source => source.stop.mock.calls.length === 1)).toBe(true);
  live[0].onended!();
  expect(dispose).toHaveBeenCalledOnce();
  expect(deck.paused).toBe(false);
  expect(read).toHaveBeenCalledOnce();
});

it("follows the compensated playhead through a loop and drains the insert before ending", async () => {
  vi.useFakeTimers();
  try {
    const { deck, audio } = await playing();
    const transport = vi.fn();
    const recording = await deck.original(mastered);
    deck.monitorThrough({
      buffers: [recording], inputs: [deck.context.destination], output: deck.context.createGain(),
      dispose: vi.fn(), latency: () => .15, transport,
    });
    await deck.playPassage(4, 3);
    const { at } = transport.mock.lastCall![0];
    expect(transport.mock.lastCall![0]).toMatchObject({ offset: 4000, loopStart: 4000, loopEnd: 7000 });
    audio.currentTime = at / audio.sampleRate + 3.1;
    expect(deck.currentTime).toBeCloseTo(6.95);
    audio.currentTime += .1;
    expect(deck.currentTime).toBeCloseTo(4.05);
    deck.currentTime = 9;
    const start = transport.mock.lastCall![0].at / audio.sampleRate;
    audio.currentTime = start + 1;
    audio.sources.at(-1)!.onended!();
    expect(deck.paused).toBe(false);
    expect(deck.currentTime).toBeCloseTo(9.85);
    audio.currentTime += .15;
    vi.advanceTimersByTime(151);
    expect(deck.ended).toBe(true);
    expect(deck.paused).toBe(true);
  } finally { vi.useRealTimers(); }
});

it("joins late tracks at the live playhead without leaving the loop", async () => {
  const { deck, audio } = await playing();
  const recording = await deck.original(mastered);
  const monitor = deck.monitorThrough({
    buffers: [recording], inputs: Array(5).fill(audio.destination),
    output: audio.createGain() as unknown as AudioNode, dispose: vi.fn(),
  });
  await deck.playPassage(4, 3);
  audio.currentTime = 4.04;
  const playhead = deck.currentTime;
  monitor.addTracks(Array(4).fill(recording));
  for (const source of audio.sources.slice(-5)) {
    expect(source).toMatchObject({ loop: true, loopStart: 4, loopEnd: 7 });
    expect(source.start.mock.lastCall?.[1]).toBeCloseTo(playhead + .02);
  }
  expect(deck.paused).toBe(false);
  expect(deck.looping).toBe(true);
  monitor.close();
});

it("loops the same passage on every input, wraps the waveform and restores the player's place", async () => {
  const { deck, audio, close } = await monitoring();
  audio.currentTime = 3.02;
  await deck.playPassage(6, 20);
  expect(deck.looping).toBe(true);
  const envelope = audio.sources.at(-6)!;
  expect(envelope.start).toHaveBeenCalledWith(3.04, 0);
  const fade = (envelope.buffer as AudioBuffer).getChannelData(0);
  expect(fade).toHaveLength(4000);
  expect([fade[0], fade[5], fade.at(-6), fade.at(-1)]).toEqual([0, 1, 1, 0]);
  for (const source of audio.sources.slice(-5)) {
    expect(source).toMatchObject({ loop: true, loopStart: 6, loopEnd: 10 });
    expect(source.start).toHaveBeenCalledWith(3.04, 6);
  }
  audio.currentTime = 11.54;
  expect(deck.currentTime).toBeCloseTo(6.5);
  deck.pause();
  await deck.play();
  expect(audio.sources.at(-6)?.start).toHaveBeenCalledWith(11.56, .5);
  expect(audio.sources.at(-1)?.start).toHaveBeenCalledWith(11.56, 6.5);
  deck.stopPassage();
  expect(deck.looping).toBe(false);
  expect(deck.paused).toBe(true);
  expect(deck.currentTime).toBeCloseTo(3);
  close();
});

it("releases the monitor once even if paused during the return fade", async () => {
  const { deck, audio, close, dispose } = await monitoring();
  const ended = audio.sources[1].onended!;
  close();
  deck.pause();
  expect(dispose).toHaveBeenCalledOnce();
  ended();
  deck.close();
  expect(dispose).toHaveBeenCalledOnce();
});

it("seeks inside the loop and continues the full song on a seek outside it", async () => {
  const { deck, audio, close } = await monitoring();
  await deck.playPassage(4, 3);
  deck.currentTime = 5;
  expect(deck.looping).toBe(true);
  deck.currentTime = 8;
  expect(deck.looping).toBe(false);
  expect(deck.paused).toBe(false);
  expect(audio.sources.at(-1)?.start.mock.lastCall?.[1]).toBe(8);
  close();
});

it("stays at the audible place when a pause follows ten quick exchanges, and silences all of them", async () => {
  const { deck, audio } = await playing();
  audio.currentTime = 1.02;
  for (let step = 0; step < 10; step++) await deck.hear(step % 2 ? mastered : original);
  expect(deck.currentTime).toBeCloseTo(1);
  deck.pause();
  expect(deck.currentTime).toBeCloseTo(1);
  for (const source of audio.sources) expect(source.stop).toHaveBeenLastCalledWith();
  const before = audio.sources.length;
  await deck.play();
  expect(audio.sources.length).toBe(before + 1);
  const [at, offset] = audio.sources.at(-1)!.start.mock.lastCall as [number, number];
  expect(at).toBeCloseTo(1.04);
  expect(offset).toBeCloseTo(1);
});

/** Play the original while its master is still being read, as after a click on the master. */
async function waitingForMaster() {
  const loading = { finish: (_: ArrayBuffer) => {}, fail: (_: Error) => {} };
  read.mockReturnValue(new Promise((resolve, reject) => { loading.finish = resolve; loading.fail = reject; }));
  const deck = new Deck(read), audio = FakeAudioContext.latest;
  await deck.hear(original, recording(10));
  await deck.play();
  return { deck, audio, loading, late: deck.hear(mastered) };
}

it("forgets a master that is removed while it still loads", async () => {
  const { deck, audio, loading, late } = await waitingForMaster();
  expect(await deck.hear({ ...original, master: null })).toBe(true);
  loading.finish(recording(10));
  expect(await late).toBe(false);
  expect(audio.sources.length).toBe(1);
  expect(read).toHaveBeenCalledOnce();
});

it("ignores the failure of a version that nobody wants any more", async () => {
  const { deck, loading, late } = await waitingForMaster();
  await deck.hear({ ...original, master: null });
  loading.fail(new Error("missing"));
  expect(await late).toBe(false);
});

it("reads nothing more once it is closed", async () => {
  const { deck, loading, late } = await waitingForMaster();
  deck.close();
  loading.finish(recording(10));
  expect(await late).toBe(false);
  expect(read).toHaveBeenCalledOnce();
});

it("plays the original at its full level once there is no quieter master left", async () => {
  const deck = new Deck(read), audio = FakeAudioContext.latest;
  const loud = { ...original, master: { ...mastered.master!, result: { ...result, loudness_before: -8 } } };
  await deck.hear(loud, recording(10));
  await deck.play();
  expect(audio.sources[0].output!.ramps.at(-1)![0]).toBeCloseTo(10 ** (-6 / 20));
  await deck.hear({ ...loud, master: null });
  expect(audio.sources[1].output!.ramps.at(-1)![0]).toBe(1);
});

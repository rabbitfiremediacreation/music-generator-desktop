import { afterEach, expect, it, vi } from "vitest";
import { backend } from "../../backend";
import { previewPlan, previewRecordings } from "../../browser-preview-mastering";
import { flashSong } from "../../flash/test-support";
import { Deck } from "../deck";
import { FakeAudioContext } from "../fake-audio";
import { defaultMasterOptions, MASTER_TRACKS } from "../types";
import { createGraph } from "./graph";
import { LiveSession } from "./session";
import type { LiveSettings, MasterPlan } from "./types";

vi.mock("./graph", () => ({ createGraph: vi.fn() }));
afterEach(() => {
  vi.restoreAllMocks();
  vi.clearAllMocks();
  vi.unstubAllGlobals();
});

const song = flashSong({});
const options = defaultMasterOptions;
const controls = { options, original: false, matchLoudness: false, proposal: {} };

function fixture(tracks = true) {
  vi.stubGlobal("AudioContext", FakeAudioContext);
  const info = previewRecordings(48, tracks);
  const open = vi.spyOn(backend, "openMasterMonitor").mockResolvedValue(info);
  const close = vi.spyOn(backend, "closeMasterMonitor").mockResolvedValue(undefined);
  const track = vi.spyOn(backend, "masterMonitorTrack").mockResolvedValue(new Uint8Array([48]).buffer);
  const plan = vi.spyOn(backend, "masterMonitorPlan").mockImplementation(async (_, value) => previewPlan(value));
  const events = { ready: vi.fn(), error: vi.fn(), meters: vi.fn() };
  const deck = new Deck(async () => new Uint8Array([48]).buffer);
  const release = vi.fn(), addTracks = vi.fn();
  const attach = vi.spyOn(deck, "monitorThrough").mockReturnValue({ close: release, addTracks });
  const configure = vi.fn<(settings: LiveSettings) => void>(), dispose = vi.fn();
  vi.mocked(createGraph).mockResolvedValue({
    configure, dispose, inputs: [], output: deck.context.destination, insert: vi.fn(), transport: vi.fn(), latency: () => 0,
  });
  const live = new LiveSession(deck, events);
  live.update(controls);
  return { live, events, open, close, track, plan, attach, release, addTracks, configure, dispose, info };
}

it("loads each input once and applies faders and A/B locally without resetting on a repeat", async () => {
  const { live, events, track, plan, attach, release, addTracks, configure, close, info } = fixture();
  await live.open(song, true);
  expect(events.ready).toHaveBeenCalledWith(info);
  expect(track.mock.calls.map(([, role]) => role)).toEqual(MASTER_TRACKS);
  expect(attach.mock.calls[0][0].buffers).toHaveLength(1);
  expect(addTracks.mock.calls[0][0]).toHaveLength(4);
  expect(configure.mock.calls.map(([settings]) => settings.options.tracks)).toEqual([false, true]);
  configure.mockClear();
  live.update({ ...controls, options: { ...options } });
  expect(configure).not.toHaveBeenCalled();
  const mix = { ...options.mix, bass: -2 };
  live.update({ ...controls, options: { ...options, mix } });
  expect(configure.mock.lastCall?.[0].options.mix).toEqual(mix);
  live.update({ ...controls, original: true });
  expect(configure.mock.lastCall?.[0].original).toBe(true);
  live.update({ ...controls, original: true, matchLoudness: true });
  expect(configure.mock.lastCall?.[0]).toMatchObject({ original: true, matchLoudness: true });
  live.update({ ...controls, options: { ...options, tracks: false } });
  expect(configure.mock.lastCall?.[0].options.tracks).toBe(false);
  expect(plan).toHaveBeenCalledOnce();
  expect(attach).toHaveBeenCalledOnce();
  live.close();
  live.close();
  expect(release).toHaveBeenCalledOnce();
  expect(close).toHaveBeenCalledExactlyOnceWith(track.mock.calls[0][0]);
});

it("defers decoding the stems until the first track mix and keeps them for the next one", async () => {
  const { live, track, addTracks, configure } = fixture();
  const stereo = { ...controls, options: { ...options, tracks: false } };
  live.update(stereo);
  await live.open(song, true);
  expect(track).not.toHaveBeenCalled();
  live.update(controls);
  live.update({ ...controls, original: true });
  expect(configure.mock.lastCall?.[0].options.tracks).toBe(false);
  await vi.waitFor(() => expect(addTracks).toHaveBeenCalledOnce());
  expect(configure.mock.lastCall?.[0].options.tracks).toBe(true);
  expect(configure.mock.lastCall?.[0].original).toBe(true);
  live.update(stereo);
  live.update(controls);
  expect(track).toHaveBeenCalledTimes(4);
  expect(addTracks).toHaveBeenCalledOnce();
  live.close();
});

it("skips intermediate presets and never applies an outdated plan", async () => {
  const { live, plan, configure, events } = fixture();
  await live.open(song, true);
  let answer!: (value: MasterPlan) => void;
  plan.mockReturnValueOnce(new Promise(resolve => { answer = resolve; }));
  for (const preset of ["clear", "warm", "punchy"] as const) {
    live.update({ ...controls, options: { ...options, preset } });
  }
  live.update({ ...controls, options: { ...options, preset: "punchy" }, original: true });
  expect(configure.mock.lastCall?.[0].original).toBe(true);
  answer({ ...previewPlan(options), gain: 33 });
  await vi.waitFor(() => expect(configure.mock.lastCall?.[0].plan).toEqual(previewPlan({ ...options, preset: "punchy" })));
  expect(configure.mock.calls.some(([settings]) => settings.plan.gain === 33)).toBe(false);
  expect(plan.mock.calls.map(([, value]) => value.preset)).toEqual(["balanced", "clear", "punchy"]);
  expect(events.error).not.toHaveBeenCalled();
  live.close();
});

it("auditions stereo without a separation and leaves the requested mix alone", async () => {
  const { live, track, configure, attach } = fixture(false);
  await live.open(song, true);
  expect(attach.mock.calls[0][0].buffers).toHaveLength(1);
  expect(track).not.toHaveBeenCalled();
  expect(configure.mock.lastCall?.[0].options.tracks).toBe(false);
  expect(options.tracks).toBe(true);
  live.close();
});

it("ignores an open that finishes after the dialog closed", async () => {
  const { live, open, close, attach, events, track } = fixture();
  const pending = live.open(song, true);
  live.close();
  await pending;
  expect(close).toHaveBeenCalledExactlyOnceWith(open.mock.calls[0][1]);
  expect(track).not.toHaveBeenCalled();
  expect(attach).not.toHaveBeenCalled();
  expect(events.ready).not.toHaveBeenCalled();
  expect(events.error).not.toHaveBeenCalled();
});

it("disposes an unconnected processor and releases the session if planning fails", async () => {
  const { live, plan, attach, dispose, events, close } = fixture();
  const failure = new Error("master_preview_failed");
  plan.mockRejectedValueOnce(failure);
  await live.open(song, true);
  expect(events.error).toHaveBeenCalledWith(failure);
  expect(attach).not.toHaveBeenCalled();
  expect(dispose).toHaveBeenCalledOnce();
  expect(close).toHaveBeenCalledOnce();
});

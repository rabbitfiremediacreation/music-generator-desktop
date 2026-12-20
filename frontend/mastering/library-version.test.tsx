// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../flash/test-support";
import { invalidateLibrary } from "../react/data";
import { Player, usePlayer } from "../react/player";
import type { Song } from "../types";
import { Deck } from "./deck";
import { FakeAudioContext } from "./fake-audio";
import { MasterSwitch } from "./MasterSwitch";
import { defaultMasterOptions, type SongMaster } from "./types";
import { useLibraryVersion } from "./useLibraryVersion";

const ipc = vi.hoisted(() => ({ song: vi.fn(), songAudio: vi.fn(), selectMaster: vi.fn() }));
vi.mock("../backend", () => ({ backend: ipc }));
const engine = { loadBlob: vi.fn(), play: vi.fn(), pause: vi.fn(), playPause: vi.fn(), destroy: vi.fn(), on: vi.fn(), setVolume: vi.fn(), getDuration: vi.fn(), getCurrentTime: vi.fn(), setOptions: vi.fn(), setTime: vi.fn(), isPlaying: vi.fn() };
const original = flashSong({ master_active: true });
const master = (finished_at: string): SongMaster => ({
  id: "master", options: defaultMasterOptions, status: "done", error: null, finished_at,
  result: { options: defaultMasterOptions, way: "stereo", loudness_before: -18, loudness_after: -14 },
});

function Listener({ song = original }: { song?: Song }) { const player = usePlayer(); useLibraryVersion(); return <button onClick={() => player.play(song)}>play</button>; }

/** Play the original without any mastering dialog. The result announces a change in the library. */
async function listen() {
  ipc.song.mockResolvedValue(original);
  const { client } = renderFlash(<><Listener /><Player /></>);
  fireEvent.click(screen.getByText("play"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  expect(ipc.songAudio.mock.calls).toEqual([["song", false]]);
  return async (song: Song) => { ipc.song.mockResolvedValue(song); await act(() => invalidateLibrary(client)); };
}

beforeEach(() => {
  vi.resetAllMocks();
  ipc.songAudio.mockImplementation(async () => new Uint8Array([10]).buffer);
  engine.on.mockReturnValue(() => {}); engine.isPlaying.mockReturnValue(true); 
  engine.getCurrentTime.mockReturnValue(4.2); engine.getDuration.mockReturnValue(10);
  Object.assign(window, { WaveSurfer: { create: () => engine } });
  vi.stubGlobal("AudioContext", FakeAudioContext);
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
});
afterEach(() => { cleanup(); localStorage.clear(); vi.unstubAllGlobals(); vi.restoreAllMocks(); });

it("loads again at the same position for the first master and exchanges every later one without loading", async () => {
  const change = await listen();
  await change({ ...original, master: master("1") });
  await waitFor(() => expect(engine.setTime).toHaveBeenCalledWith(4.2));
  await waitFor(() => expect(engine.play).toHaveBeenCalledTimes(2));
  await change({ ...original, master: master("2") });
  await waitFor(() => expect(FakeAudioContext.latest.sources.length).toBe(0));
  await waitFor(() => expect(ipc.songAudio.mock.calls).toEqual([["song", false], ["song", true], ["song", false], ["song", true]]));
  await change({ ...original, title: "Renamed", master: master("2") });
  expect(ipc.songAudio).toHaveBeenCalledTimes(4);
  expect(engine.loadBlob).toHaveBeenCalledTimes(2);
});

it("stays paused when the first master arrives during a pause", async () => {
  const change = await listen();
  engine.isPlaying.mockReturnValue(false);
  await change({ ...original, master: master("1") });
  await waitFor(() => expect(engine.setTime).toHaveBeenCalledWith(4.2));
  expect(engine.play).toHaveBeenCalledOnce();
});

it("follows the choice of the original, another quality level and the removal", async () => {
  const change = await listen(), hear = vi.spyOn(Deck.prototype, "hear");
  await change({ ...original, master: master("1") });
  await waitFor(() => expect(hear).toHaveBeenCalledOnce());
  for (const next of [
    { ...original, master: master("1"), master_active: false },
    { ...original, file: "better.wav", master: master("1"), master_active: false },
    { ...original, master: master("2") },
    { ...original },
  ]) {
    await change(next);
    await waitFor(() => expect(hear).toHaveBeenLastCalledWith(next));
  }
  fireEvent.click(screen.getByRole("button", { name: "Play" }));
  await waitFor(() => expect(engine.playPause).toHaveBeenCalledOnce());
});

it("exchanges the version at once and stores quick choices one after another", async () => {
  const hear = vi.spyOn(Deck.prototype, "hear"), stored: (() => void)[] = [];
  const mastered = { ...original, master: master("1") };
  let library: Song = mastered;
  ipc.song.mockImplementation(() => Promise.resolve(library));
  ipc.selectMaster.mockImplementation((_, chosen: boolean) => new Promise<void>(resolve => stored.push(() => {
    library = { ...mastered, master_active: chosen };
    resolve();
  })));
  renderFlash(<><Listener song={mastered} /><MasterSwitch song={mastered} /><Player /></>);
  fireEvent.click(screen.getByText("play"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  for (const name of ["Original", "Master", "Original"]) {
    fireEvent.click(screen.getByRole("radio", { name }));
    await waitFor(() => expect(screen.getByRole<HTMLInputElement>("radio", { name }).checked).toBe(true));
  }
  expect(hear.mock.calls.slice(1).map(([song]) => song.master_active)).toEqual([false, true, false]);
  for (const count of [1, 2, 3]) {
    await waitFor(() => expect(stored.length).toBe(count));
    await act(async () => stored[count - 1]());
  }
  expect(ipc.selectMaster.mock.calls.map(([, chosen]) => chosen)).toEqual([false, true, false]);
  expect(hear).toHaveBeenCalledTimes(4);
});

// @vitest-environment happy-dom
import { useQuery } from "@tanstack/react-query";
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../flash/test-support";
import { invalidateLibrary, queryKeys } from "../react/data";
import { Player, usePlayer } from "../react/player";
import type { Song } from "../types";
import { Deck } from "./deck";
import { FakeAudioContext, FakeOfflineAudioContext } from "./fake-audio";
import { MasterSwitch } from "./MasterSwitch";
import { defaultMasterOptions, type SongMaster } from "./types";
import { useLibraryVersion } from "./useLibraryVersion";

const ipc = vi.hoisted(() => ({ song: vi.fn(), songAudio: vi.fn(), selectMaster: vi.fn() }));
vi.mock("../backend", () => ({ backend: ipc }));
const engine = { loadBlob: vi.fn(), play: vi.fn(), pause: vi.fn(), playPause: vi.fn(), destroy: vi.fn(), on: vi.fn(), setVolume: vi.fn(), getDuration: vi.fn(), getCurrentTime: vi.fn(), setOptions: vi.fn(), setTime: vi.fn(), isPlaying: vi.fn() };
const created = vi.fn();
const original = flashSong({ master_active: true });
const master = (finished_at: string): SongMaster => ({
  id: "master", options: defaultMasterOptions, status: "done", error: null, finished_at,
  result: { options: defaultMasterOptions, way: "stereo", loudness_before: -18, loudness_after: -14 },
});

function Listener({ song = original, range }: { song?: Song; range?: [number, number] }) {
  const player = usePlayer();
  useLibraryVersion();
  return <><button onClick={() => player.play(song, range)}>play</button><button onClick={() => player.play({ ...original, id: "other" })}>other</button></>;
}

/** The switch as the app shows it, with the current state of the library. */
function LibrarySwitch({ song }: { song: Song }) {
  const { data } = useQuery<Song>({ queryKey: queryKeys.song(song.id), queryFn: () => ipc.song(song.id), initialData: song });
  return <MasterSwitch song={data} />;
}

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
  Object.assign(window, { WaveSurfer: { create: (options: unknown) => { created(options); return engine; } } });
  vi.stubGlobal("AudioContext", FakeAudioContext);
  vi.stubGlobal("OfflineAudioContext", FakeOfflineAudioContext);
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

/** Start the original of a mastered song. Its master answers only through the returned functions, and the library remembers the choice. */
function start(loudness_before = -18) {
  const loading = { finish: () => {}, fail: () => {} };
  const song: Song = { ...original, master_active: false, master: { ...master("1"), result: { ...master("1").result!, loudness_before } } };
  ipc.song.mockResolvedValue(song);
  ipc.selectMaster.mockImplementation(async (_, master_active: boolean) => { ipc.song.mockResolvedValue({ ...song, master_active }); });
  ipc.songAudio.mockImplementation((_, chosen: boolean) => chosen
    ? new Promise((resolve, reject) => { loading.finish = () => resolve(new Uint8Array([10]).buffer); loading.fail = () => reject(new Error("EncodingError")); })
    : Promise.resolve(new Uint8Array([10]).buffer));
  const { client } = renderFlash(<><Listener song={song} /><LibrarySwitch song={song} /><Player /></>);
  fireEvent.click(screen.getByText("play"));
  const change = async (next: Song) => { ipc.song.mockResolvedValue(next); await act(() => invalidateLibrary(client)); };
  return { song, loading, change };
}

/** Listen to the original from `start`. */
async function compare(loudness_before?: number) {
  const started = start(loudness_before);
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  await act(() => playingDeck().play());
  return { ...started, audio: FakeAudioContext.latest };
}
const chooseMaster = () => fireEvent.click(screen.getByRole("radio", { name: "Master" }));
const readings = (chosen: boolean) => ipc.songAudio.mock.calls.filter(([, master]) => master === chosen).length;

/** The player hands its deck to the waveform, which the tests replace. */
const playingDeck = () => created.mock.lastCall![0].media as Deck;

it("never plays a master that was removed while the switch to it was still loading", async () => {
  const { song, loading, audio, change } = await compare(), hear = vi.spyOn(Deck.prototype, "hear");
  fireEvent.click(screen.getByRole("radio", { name: "Master" }));
  const removed = { ...song, master: null };
  await change(removed);
  await waitFor(() => expect(hear).toHaveBeenLastCalledWith(removed));
  await act(async () => loading.finish());
  expect(audio.sources.length).toBe(1);
});

it("raises the original to its full level when its quieter master is removed", async () => {
  const { song, audio, change } = await compare(-8);
  await change({ ...song, master: null });
  await waitFor(() => expect(audio.sources.at(-1)!.output!.ramps.at(-1)![0]).toBe(1));
});

it("stores a choice only after the version became audible", async () => {
  const { loading, audio } = await compare();
  fireEvent.click(screen.getByRole("radio", { name: "Master" }));
  await act(async () => {});
  expect(ipc.selectMaster).not.toHaveBeenCalled();
  await act(async () => loading.finish());
  await waitFor(() => expect(ipc.selectMaster).toHaveBeenCalledWith("song", true));
  expect(audio.sources.length).toBe(2);
});

it("keeps the choice of the library when the other version cannot be played, and says so", async () => {
  const { loading, audio } = await compare();
  fireEvent.click(screen.getByRole("radio", { name: "Master" }));
  await act(async () => loading.fail());
  await waitFor(() => expect(screen.getByRole("alert").textContent).toContain("cannot be played"));
  expect(ipc.selectMaster).not.toHaveBeenCalled();
  expect(audio.sources.length).toBe(1);
  expect(screen.getByRole<HTMLInputElement>("radio", { name: "Original" }).checked).toBe(true);
});

it("stops instead of playing another version than the library when that one cannot be played", async () => {
  const { song, loading, change } = await compare();
  await change({ ...song, master_active: true, master: master("2") });
  await waitFor(() => expect(ipc.songAudio).toHaveBeenCalledTimes(3));
  await act(async () => loading.fail());
  await waitFor(() => expect(ipc.songAudio).toHaveBeenCalledTimes(4));
  await act(async () => loading.fail());
  expect((await screen.findByRole("alert")).textContent).toContain("EncodingError");
  expect(engine.pause).toHaveBeenCalled();
});

it("returns to the version of the library when the choice cannot be stored", async () => {
  const { loading, audio } = await compare();
  await act(async () => loading.finish());
  ipc.selectMaster.mockRejectedValue(new Error("locked"));
  chooseMaster();
  await waitFor(() => expect(screen.getByRole("alert").textContent).toContain("locked"));
  await waitFor(() => expect(audio.sources.length).toBe(3));
  expect(screen.getByRole<HTMLInputElement>("radio", { name: "Original" }).checked).toBe(true);
});

it("tries again after a failure instead of storing a version that was never heard", async () => {
  const { audio, loading } = await compare();
  await act(async () => loading.fail());
  ipc.songAudio.mockRejectedValue(new Error("EncodingError"));
  await act(async () => {});
  for (let attempt = 1; attempt <= 2; attempt++) {
    const before = readings(true);
    await waitFor(() => expect(screen.getByRole<HTMLInputElement>("radio", { name: "Original" }).checked).toBe(true));
    chooseMaster();
    await screen.findByRole("alert");
    await waitFor(() => expect(readings(true)).toBeGreaterThan(before));
  }
  expect(ipc.selectMaster).not.toHaveBeenCalled();
  expect(audio.sources.length).toBe(1);
});

it("stores a choice made while the song still loads only once it can be heard", async () => {
  engine.loadBlob.mockReturnValueOnce(new Promise(() => {}));
  const { loading } = start();
  await waitFor(() => expect(engine.loadBlob).toHaveBeenCalledOnce());
  const before = readings(true);
  chooseMaster();
  await waitFor(() => expect(readings(true)).toBe(before + 1));
  expect(ipc.selectMaster).not.toHaveBeenCalled();
  await act(async () => loading.finish());
  await waitFor(() => expect(ipc.selectMaster).toHaveBeenCalledExactlyOnceWith("song", true));
});

it("returns to the version of the library when a choice made during loading cannot be played", async () => {
  engine.loadBlob.mockReturnValueOnce(new Promise(() => {}));
  const { loading } = start();
  await waitFor(() => expect(engine.loadBlob).toHaveBeenCalledOnce());
  const before = readings(true);
  chooseMaster();
  await waitFor(() => expect(readings(true)).toBe(before + 1));
  await act(async () => loading.fail());
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  expect(ipc.songAudio.mock.calls.filter(([, chosen]) => !chosen).length).toBe(2);
  expect(ipc.selectMaster).not.toHaveBeenCalled();
});

it("forgets a choice when another song starts before it was heard", async () => {
  const { loading } = await compare();
  chooseMaster();
  fireEvent.click(screen.getByText("other"));
  await act(async () => loading.finish());
  await waitFor(() => expect(engine.play).toHaveBeenCalledTimes(2));
  expect(ipc.selectMaster).not.toHaveBeenCalled();
});

it("takes over a new master at once, even while a choice of the old one still loads", async () => {
  const { song, loading, audio, change } = await compare();
  chooseMaster();
  const { finish } = loading;
  await change({ ...song, master_active: true, master: master("2") });
  await waitFor(() => expect(readings(true)).toBe(2));
  await act(async () => finish());
  expect(audio.sources.length).toBe(1);
  await act(async () => loading.finish());
  await waitFor(() => expect(audio.sources.length).toBe(2));
  expect(ipc.selectMaster).not.toHaveBeenCalled();
});

it("keeps a newer choice when storing the previous one fails", async () => {
  const { loading } = await compare(), hear = vi.spyOn(Deck.prototype, "hear");
  await act(async () => loading.finish());
  let refuse = () => {};
  ipc.selectMaster.mockReturnValueOnce(new Promise((_, reject) => { refuse = () => reject(new Error("locked")); }));
  chooseMaster();
  await waitFor(() => expect(ipc.selectMaster).toHaveBeenCalledOnce());
  for (const name of ["Original", "Master"]) {
    fireEvent.click(screen.getByRole("radio", { name }));
    await waitFor(() => expect(screen.getByRole<HTMLInputElement>("radio", { name }).checked).toBe(true));
  }
  await act(async () => refuse());
  await waitFor(() => expect(ipc.selectMaster).toHaveBeenLastCalledWith("song", true));
  expect(hear.mock.calls.at(-1)![0].master_active).toBe(true);
});

it("still stops at the end of a range after the first master has loaded the song again", async () => {
  ipc.song.mockResolvedValue(original);
  const { client } = renderFlash(<><Listener range={[2, 5]} /><Player /></>);
  fireEvent.click(screen.getByText("play"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledExactlyOnceWith(2, 5));
  ipc.song.mockResolvedValue({ ...original, master: master("1") });
  await act(() => invalidateLibrary(client));
  await waitFor(() => expect(engine.play).toHaveBeenLastCalledWith(undefined, 5));
});

it("does not turn off a new master for a waiting choice between the old recordings", async () => {
  const { song, loading, audio, change } = await compare();
  chooseMaster();
  await waitFor(() => expect(screen.getByRole<HTMLInputElement>("radio", { name: "Master" }).checked).toBe(true));
  const { fail } = loading;
  fireEvent.click(screen.getByRole("radio", { name: "Original" }));
  await change({ ...song, master_active: true, master: master("2") });
  await waitFor(() => expect(readings(true)).toBe(2));
  await act(async () => loading.finish());
  await waitFor(() => expect(audio.sources.length).toBe(2));
  const answers = ipc.song.mock.calls.length;
  await act(async () => fail());
  await waitFor(() => expect(ipc.song.mock.calls.length).toBeGreaterThan(answers));
  await act(async () => {});
  expect(ipc.selectMaster).not.toHaveBeenCalled();
});

it("forgets that a master could not be played once a new one replaced it", async () => {
  const { song, loading, audio, change } = await compare();
  chooseMaster();
  await act(async () => loading.fail());
  expect((await screen.findByRole("alert")).textContent).toContain("cannot be played");
  await change({ ...song, master_active: true, master: master("2") });
  await waitFor(() => expect(readings(true)).toBe(2));
  await act(async () => loading.finish());
  await waitFor(() => expect(audio.sources.length).toBe(2));
  expect(screen.queryByRole("alert")).toBeNull();
});

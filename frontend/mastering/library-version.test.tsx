// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../flash/test-support";
import { invalidateLibrary } from "../react/data";
import { Player, usePlayer } from "../react/player";
import type { Song } from "../types";
import { defaultMasterOptions, type SongMaster } from "./types";
import { useLibraryVersion } from "./useLibraryVersion";

const ipc = vi.hoisted(() => ({ song: vi.fn(), songAudio: vi.fn() }));
vi.mock("../backend", () => ({ backend: ipc }));
const engine = { loadBlob: vi.fn(), play: vi.fn(), pause: vi.fn(), playPause: vi.fn(), destroy: vi.fn(), on: vi.fn(), setVolume: vi.fn(), getDuration: vi.fn(), getCurrentTime: vi.fn(), setOptions: vi.fn(), setTime: vi.fn(), isPlaying: vi.fn(), getDecodedData: vi.fn() };
const original = flashSong({ master_active: true });
const master = (finished_at: string): SongMaster => ({
  id: "master", options: defaultMasterOptions, status: "done", error: null, finished_at,
  result: { options: defaultMasterOptions, way: "stereo", loudness_before: -18, loudness_after: -14 },
});

function Listener() { const player = usePlayer(); useLibraryVersion(); return <button onClick={() => player.play(original)}>play</button>; }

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
  ipc.songAudio.mockResolvedValue(new ArrayBuffer(4));
  engine.on.mockReturnValue(() => {}); engine.isPlaying.mockReturnValue(true); engine.getDecodedData.mockReturnValue(null);
  engine.getCurrentTime.mockReturnValue(4.2); engine.getDuration.mockReturnValue(10);
  Object.assign(window, { WaveSurfer: { create: () => engine } });
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
});
afterEach(() => { cleanup(); localStorage.clear(); vi.unstubAllGlobals(); });

it("continues with every new master at the same position while the dialog is closed", async () => {
  const change = await listen();
  await change({ ...original, master: master("1") });
  await waitFor(() => expect(engine.setTime).toHaveBeenCalledWith(4.2));
  expect(ipc.songAudio).toHaveBeenLastCalledWith("song", true);
  await change({ ...original, master: master("2") });
  await waitFor(() => expect(engine.setTime).toHaveBeenCalledTimes(2));
  await change({ ...original, title: "Renamed", master: master("2") });
  expect(ipc.songAudio).toHaveBeenCalledTimes(3);
});

it("follows the choice of the original, another quality level and the removal", async () => {
  const change = await listen();
  for (const next of [
    { ...original, master: master("1") },
    { ...original, master: master("1"), master_active: false },
    { ...original, file: "better.wav" },
  ]) {
    ipc.songAudio.mockClear();
    await change(next);
    await waitFor(() => expect(ipc.songAudio).toHaveBeenCalledOnce());
  }
  fireEvent.click(screen.getByRole("button", { name: "Play" }));
  await waitFor(() => expect(engine.playPause).toHaveBeenCalledOnce());
});

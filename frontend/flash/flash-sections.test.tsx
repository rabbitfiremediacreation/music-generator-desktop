// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import { Player, usePlayer } from "../react/player";
import type { Song } from "../types";
import { FakeAudioContext, FakeOfflineAudioContext } from "../mastering/fake-audio";
import { defaultMasterOptions } from "../mastering/types";
import { FlashSections } from "./FlashSections";
import { FlashSongDetails } from "./FlashSongDetails";
import { flashSong, renderFlash } from "./test-support";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const sections = [{ name: "intro", start: 0, end: 8.2 }, { name: "chorus", start: 8.2, end: 30 }, { name: "Solo", start: 30, end: 60 }];
const handlers = new Map<string, Set<() => void>>();
let time = 0;
const engine = {
  loadBlob: vi.fn(async () => {}), play: vi.fn(async (start?: number) => {
    if (start === undefined) return;
    time = start;
    handlers.get("timeupdate")?.forEach(callback => callback());
  }), pause: vi.fn(), playPause: vi.fn(async () => {}), destroy: vi.fn(),
  on: (name: string, callback: () => void) => {
    const known = handlers.get(name) ?? new Set();
    handlers.set(name, known.add(callback));
    return () => { known.delete(callback); };
  },
  isPlaying: () => true, setTime: (at: number) => { time = at; }, setVolume: vi.fn(), setOptions: vi.fn(), getDuration: () => 60, getCurrentTime: () => time,
};
const emit = (name: string, at = time) => act(() => { time = at; handlers.get(name)?.forEach(callback => callback()); });

const result = { options: defaultMasterOptions, way: "stereo", loudness_before: -18, loudness_after: -14 } as const;
const mastered = (song: Song): Song => ({ ...song, master_active: true, master: { id: "m", options: defaultMasterOptions, status: "done", error: null, finished_at: "1", result } });
function Start({ song }: { song: Song }) { const player = usePlayer(); return <><button onClick={() => player.play(song)}>start</button><button onClick={() => player.hear(mastered(song))}>master</button></>; }
async function load(song: Song) {
  renderFlash(<><Start song={song} /><Player><FlashSections /></Player></>);
  fireEvent.click(screen.getByText("start"));
  await waitFor(() => expect(engine.play).toHaveBeenCalled());
  emit("play");
  engine.play.mockClear();
}

beforeEach(() => {
  setLang("de"); time = 0; handlers.clear(); vi.clearAllMocks();
  Object.assign(window, { WaveSurfer: { create: () => engine } });
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.stubGlobal("OfflineAudioContext", FakeOfflineAudioContext);
  mocks.invoke.mockImplementation(async (name: string) => name === "flash_sections" ? sections
    : name === "flash_continuation" ? { retake: true, extend: false } : name === "read_song_audio" ? new ArrayBuffer(4) : undefined);
});
afterEach(() => { cleanup(); localStorage.clear(); vi.unstubAllGlobals(); });

it("shows the named sections as approximate and jumps to one", async () => {
  await load(flashSong());
  fireEvent.click(await screen.findByRole("button", { name: "Refrain, etwa bei 0:08" }));
  expect(engine.play).toHaveBeenCalledExactlyOnceWith(8.2);
  expect(screen.getByRole("button", { name: "Solo, etwa bei 0:30" })).toBeTruthy();
  expect(screen.getByText("Positionen ungefähr")).toBeTruthy();
  emit("timeupdate", 31);
  expect(screen.getByRole("button", { current: true }).textContent).toBe("Solo");
});

it("repeats the current section until the loop is released", async () => {
  await load(flashSong());
  const loop = await screen.findByRole("button", { name: /Songpart wiederholen/ });
  emit("timeupdate", 9);
  fireEvent.click(loop);
  emit("timeupdate", 29.9);
  expect(engine.play).not.toHaveBeenCalled();
  emit("timeupdate", 30.1);
  expect(engine.play).toHaveBeenCalledExactlyOnceWith(8.2);
  fireEvent.click(screen.getByRole("button", { name: "Solo, etwa bei 0:30" }));
  expect(time).toBe(30);
  emit("finish", 60);
  expect(engine.play).toHaveBeenLastCalledWith(30);
  engine.play.mockClear();
  emit("pause");
  emit("timeupdate", 60);
  expect(engine.play).not.toHaveBeenCalled();
  fireEvent.click(loop);
  emit("finish", 60);
  expect(engine.play).not.toHaveBeenCalled();
});

it("keeps repeating a section when the first master loads the song again", async () => {
  vi.stubGlobal("AudioContext", FakeAudioContext);
  await load(flashSong());
  const button = () => screen.findByRole("button", { name: /Songpart wiederholen/ });
  emit("timeupdate", 9);
  fireEvent.click(await button());
  fireEvent.click(screen.getByText("master"));
  await waitFor(() => expect(engine.loadBlob).toHaveBeenCalledTimes(2));
  expect((await button()).getAttribute("aria-pressed")).toBe("true");
  emit("play");
  emit("timeupdate", 30.1);
  expect(engine.play).toHaveBeenLastCalledWith(8.2);
});

it("leaves songs without a readable score as they were", async () => {
  await load(flashSong({ result_meta: { duration: 60, flash: { session_id: "abc", score: null } } }));
  expect(screen.queryByRole("group", { name: "Songparts" })).toBeNull();
  expect(mocks.invoke).not.toHaveBeenCalledWith("flash_sections", expect.anything());
  cleanup();
  mocks.invoke.mockImplementation(async (name: string) => { if (name === "flash_sections") throw "flash_score_bar:4:"; return new ArrayBuffer(4); });
  await load(flashSong());
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_sections", { id: "song" }));
  expect(screen.queryByRole("group", { name: "Songparts" })).toBeNull();
  expect(screen.queryByRole("alert")).toBeNull();
});

it("shows any section name as text and calculates anew for another version", async () => {
  mocks.invoke.mockImplementation(async (name: string) => name === "flash_sections" ? [{ name: "__proto__", start: 0, end: 60 }]
    : name === "flash_continuation" ? { retake: true, extend: false } : new ArrayBuffer(4));
  const view = renderFlash(<FlashSongDetails showVersions song={flashSong({ file: "a.wav" })} onReuse={() => {}} />);
  const requests = () => mocks.invoke.mock.calls.filter(([name]) => name === "flash_sections").length;
  await waitFor(() => expect(requests()).toBe(1));
  view.update(<FlashSongDetails showVersions song={flashSong({ file: "b.wav" })} onReuse={() => {}} />);
  await waitFor(() => expect(requests()).toBe(2));
  cleanup();
  await load(flashSong());
  expect(await screen.findByRole("button", { name: "__proto__, etwa bei 0:00" })).toBeTruthy();
});

it("starts a retake at a section", async () => {
  renderFlash(<FlashSongDetails showVersions song={flashSong()} onReuse={() => {}} />);
  fireEvent.click(await screen.findByRole("radio", { name: "Ab einer Stelle neu" }));
  const chorus = await screen.findByRole("button", { name: "Refrain · ≈ 0:08" });
  fireEvent.click(chorus);
  expect(chorus.getAttribute("aria-pressed")).toBe("true");
  expect(screen.getByRole<HTMLInputElement>("spinbutton").value).toBe("8.2");
  expect(screen.queryByRole("button", { name: /Intro ·/ })).toBeNull();
});

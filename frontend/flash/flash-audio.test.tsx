// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import { usePlayer } from "../react/player";
import { FlashLive } from "./FlashLive";
import { FlashSongDetails } from "./FlashSongDetails";
import { flashOptionsProblem, flashRequest, reusedFlashOptions } from "./options";
import { PreviewPlayer } from "./preview-player";
import { flashSong, liveFixture, renderFlash } from "./test-support";
import type { FlashLiveStatus } from "./types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

/** A clock the test moves by hand; every started source records its time and samples. */
class FakeContext {
  static current: FakeContext;
  currentTime = 0; destination = {}; closed = false;
  started: { at: number; samples: number[]; frames: number }[] = [];
  constructor() { FakeContext.current = this; }
  createGain() { return { gain: { value: 1 }, connect() {} }; }
  createBuffer(_channels: number, length: number) {
    const channels = [new Float32Array(length), new Float32Array(length)];
    return { length, getChannelData: (index: number) => channels[index] };
  }
  createBufferSource() {
    const started = this.started;
    const source = {
      buffer: null as null | ReturnType<FakeContext["createBuffer"]>, connect() {}, stop() {}, onended: null,
      start(at: number) { started.push({ at, samples: [...source.buffer!.getChannelData(0).slice(0, 1)], frames: source.buffer!.length }); },
    };
    return source;
  }
  async close() { this.closed = true; }
}

let live: FlashLiveStatus | null = liveFixture;
const pcmCalls = () => mocks.invoke.mock.calls.filter(([name]) => name === "flash_pcm").map(([, args]) => args as { start: number; frames: number });
beforeEach(() => {
  setLang("de"); live = liveFixture;
  vi.stubGlobal("AudioContext", FakeContext);
  mocks.invoke.mockReset().mockImplementation(async (name: string, args?: { start: number; frames: number }) => {
    if (name === "flash_live") return live;
    if (name === "flash_continuation") return { retake: true, extend: false };
    if (name === "flash_pcm") {
      const samples = new Float32Array(args!.frames * 2).fill(args!.start);
      return samples.buffer;
    }
    if (name === "generation_policy") return { backend: "gpu", available: true };
    if (name === "generate") return { ids: ["new"] };
  });
});
afterEach(() => { cleanup(); vi.unstubAllGlobals(); vi.useRealTimers(); });

it("plays confirmed audio without gaps, repeats or unbounded buffering", async () => {
  vi.useFakeTimers();
  const player = new PreviewPlayer("song", 1, () => {});
  player.update(30 * 48_000, false);
  await vi.advanceTimersByTimeAsync(0);
  const context = FakeContext.current;
  const ahead = context.started.reduce((total, chunk) => total + chunk.frames, 0) / 48_000;
  expect(ahead).toBeGreaterThanOrEqual(10);
  expect(ahead).toBeLessThanOrEqual(12);
  context.currentTime = 8;
  expect(player.position).toBeCloseTo(8 - context.started[0].at);
  player.update(30 * 48_000, false);
  await vi.advanceTimersByTimeAsync(0);
  for (const time of [16, 24, 32, 40]) { context.currentTime = time; await vi.advanceTimersByTimeAsync(400); }
  let frame = 0;
  for (const [index, chunk] of context.started.entries()) {
    expect(chunk.samples[0]).toBe(frame);
    if (index) expect(chunk.at).toBeGreaterThanOrEqual(context.started[index - 1].at + context.started[index - 1].frames / 48_000 - 1e-9);
    frame += chunk.frames;
  }
  expect(frame).toBe(30 * 48_000);
  expect(pcmCalls().every(({ start, frames }) => start + frames <= 30 * 48_000)).toBe(true);
  player.close();
  expect(context.closed).toBe(true);
});

it("waits for a useful amount of audio but plays a short ending completely", async () => {
  vi.useFakeTimers();
  const player = new PreviewPlayer("song", 1, () => {});
  player.update(1000, false);
  await vi.advanceTimersByTimeAsync(800);
  expect(pcmCalls()).toEqual([]);
  player.update(1000, true);
  await vi.advanceTimersByTimeAsync(0);
  expect(pcmCalls()).toHaveLength(1);
  player.close();
});

it("keeps listening, pausing and stopping as separate actions", async () => {
  const song = flashSong({ status: "running", result_meta: null });
  renderFlash(<FlashLive song={song} />);
  expect(await screen.findByText("0:10 bereit")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Jetzt anhören" }));
  await waitFor(() => expect(pcmCalls().length).toBeGreaterThan(0));
  fireEvent.click(screen.getByRole("button", { name: "Anhören beenden" }));
  expect(FakeContext.current.closed).toBe(true);
  expect(mocks.invoke.mock.calls.some(([name]) => name === "flash_control")).toBe(false);

  live = { ...liveFixture, status: "paused" };
  fireEvent.click(screen.getByRole("button", { name: "Generierung pausieren" }));
  expect(await screen.findByText("Generierung pausiert")).toBeTruthy();
  expect(mocks.invoke).toHaveBeenCalledWith("flash_control", { songId: "song", action: "pause" });
  live = { ...liveFixture, keep: true };
  await waitFor(() => expect(screen.getByRole<HTMLButtonElement>("button", { name: "Stoppen und als Entwurf behalten" }).disabled).toBe(false));
  fireEvent.click(screen.getByRole("button", { name: "Stoppen und als Entwurf behalten" }));
  expect(await screen.findByText("Entwurf wird gespeichert …")).toBeTruthy();
  expect(mocks.invoke).toHaveBeenCalledWith("flash_control", { songId: "song", action: "stop_and_keep" });
});

it("continues the saved song at the position the preview reached", async () => {
  let range: [number, number] | undefined;
  function Probe() { range = usePlayer().range; return null; }
  const running = flashSong({ status: "running", result_meta: null });
  const view = renderFlash(<><FlashLive song={running} /><Probe /></>);
  fireEvent.click(await screen.findByRole("button", { name: "Jetzt anhören" }));
  await waitFor(() => expect(FakeContext.current.started.length).toBeGreaterThan(0));
  FakeContext.current.currentTime = 5 + FakeContext.current.started[0].at;
  await act(async () => view.update(<><FlashLive song={flashSong()} /><Probe /></>));
  expect(FakeContext.current.closed).toBe(true);
  expect(range![0]).toBeCloseTo(5);
  expect(range![1]).toBe(60);
});

it("queues a retake as a linked version and leaves the original untouched", async () => {
  const song = flashSong();
  const before = structuredClone(song);
  renderFlash(<FlashSongDetails showVersions song={song} onReuse={() => {}} />);
  fireEvent.click(await screen.findByRole("radio", { name: "Ab einer Stelle neu" }));
  const start = screen.getByRole<HTMLButtonElement>("button", { name: "Neues Ende erzeugen" });
  const seconds = screen.getByRole("spinbutton");
  fireEvent.change(seconds, { target: { value: "60" } });
  expect(start.disabled).toBe(true);
  fireEvent.change(seconds, { target: { value: "12.5" } });
  fireEvent.click(start);
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("generate", { request: expect.objectContaining({
    group_id: "group", seed: -1, variants: 1, instrumental: true, flash: { retake: { song_id: "song", seconds: 12.5 } },
  }) }));
  expect(song).toEqual(before);
});

it("hands the generated score to a new song and marks drafts", () => {
  const onReuse = vi.fn();
  renderFlash(<FlashSongDetails showVersions song={flashSong({ result_meta: { duration: 9, duration_source: "wav", flash: { score: "K:C\nCDEF|", draft: true } } })} onReuse={onReuse} />);
  expect(screen.getByText("Entwurf")).toBeTruthy();
  expect(screen.queryByRole("radio", { name: "Ab einer Stelle neu" })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Stil im Formular ändern" }));
  expect(onReuse.mock.calls[0][0].params).toMatchObject({ seed: -1, flash: { score: "K:C\nCDEF|", source_song_id: "song" } });
});

it("sends only options that have an effect and checks scores before the request", () => {
  expect(flashRequest({}, false)).toBeUndefined();
  expect(flashRequest({ auto_duration: false, score: " ", score_semitones: 2, compose: false, language: "de" }, true)).toEqual({ compose: false });
  expect(flashRequest({ score: "K:C\nC|", compose: true, score_semitones: 2 }, false)).toEqual({ score: "K:C\nC|", score_semitones: 2 });
  expect(flashOptionsProblem({ score: "CDEF|" })).toBe("flash_invalid_score");
  expect(flashOptionsProblem({ score: "X:1\nK:C\nCDEF|" })).toBeUndefined();
  expect(flashOptionsProblem({ bpm: 301 })).toBe("flash_invalid_options");
  expect(flashOptionsProblem({}, "ä".repeat(4000), "x".repeat(97))).toBe("flash_text_too_long");
  const song = flashSong({ params: { flash: { bpm: 90, retake: { song_id: "other", seconds: 3 } } } });
  expect(reusedFlashOptions(song)).toEqual({ bpm: 90 });
});

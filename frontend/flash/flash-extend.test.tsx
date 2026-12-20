// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import type { Song } from "../types";
import { FlashExtend, FlashExtended } from "./FlashExtend";
import { extensionRequest, extensionStart, suggestedLength } from "./extension";
import { FlashSongDetails } from "./FlashSongDetails";
import { flashSong, renderFlash } from "./test-support";
import type { FlashContinuation } from "./types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

let continuation: FlashContinuation = { retake: true, extend: true };
const sung = (patch: Partial<Song> = {}) => flashSong({
  lyrics: "[Verse]\nOld words", ...patch,
  params: { ...flashSong().params, lyrics: "[Verse]\nOld words", instrumental: false, duration: 600, seed: 7, variants: 4, flash: { auto_duration: true, bpm: 90 }, ...patch.params },
});
const start = () => screen.findByRole<HTMLButtonElement>("button", { name: "Song verlängern" });
const requests = () => mocks.invoke.mock.calls.filter(([name]) => name === "generate").map(([, args]) => args.request);
beforeEach(() => {
  setLang("de"); continuation = { retake: true, extend: true };
  mocks.invoke.mockReset().mockImplementation(async (name: string) => {
    if (name === "flash_continuation") return continuation;
    if (name === "flash_sections") return [];
    if (name === "generation_policy") return { backend: "gpu", available: true };
    if (name === "generate") return { ids: ["new"] };
  });
});
afterEach(cleanup);

it("queues a longer linked version and leaves the original untouched", async () => {
  const song = sung(), before = structuredClone(song);
  renderFlash(<FlashExtend song={song} duration={60.4} />);
  const button = await start();
  expect(screen.getByText(/behält die Aufnahme bis etwa 0:50/)).toBeTruthy();
  fireEvent.change(screen.getByRole("textbox", { hidden: true }), { target: { value: "[Verse]\nOld words\n\n[Chorus]\nMore" } });
  fireEvent.click(button);
  expect(await screen.findByText("Die verlängerte Version ist in der Warteschlange.")).toBeTruthy();
  expect(requests()).toEqual([expect.objectContaining({
    group_id: "group", seed: -1, variants: 1, instrumental: false, duration: 91, lyrics: "[Verse]\nOld words\n\n[Chorus]\nMore",
    flash: { bpm: 90, retake: { song_id: "song", seconds: 50.4, extend: true } },
  })]);
  expect(song).toEqual(before);
});

it("accepts only lengths that add music and that the model can write", async () => {
  renderFlash(<FlashExtend song={flashSong()} duration={60} />);
  const button = await start(), length = screen.getByRole("spinbutton", { hidden: true });
  expect(screen.queryByRole("textbox", { hidden: true })).toBeNull();
  for (const [value, refused] of [["69", true], ["70", false], ["600", false], ["601", true], ["", true]] as const) {
    fireEvent.change(length, { target: { value } });
    expect(button.disabled).toBe(refused);
  }
  expect([suggestedLength(60), suggestedLength(585)]).toEqual([90, 600]);
  expect([extensionStart(60), extensionStart(12)]).toEqual([50, 6]);
});

it("explains texts that are too long for the model", async () => {
  renderFlash(<FlashExtend song={sung()} duration={60} />);
  const button = await start();
  fireEvent.change(screen.getByRole("textbox", { hidden: true }), { target: { value: "x".repeat(4097) } });
  expect(screen.getByRole("alert").textContent).toContain("4.096");
  expect(button.disabled).toBe(true);
});

it("is not offered where the song cannot be extended", async () => {
  continuation = { retake: true, extend: false };
  renderFlash(<FlashSongDetails showVersions song={flashSong()} onReuse={() => {}} />);
  expect(await screen.findByRole("radio", { name: "Ab einer Stelle neu" })).toBeTruthy();
  expect(screen.queryByRole("radio", { name: "Verlängern" })).toBeNull();
  cleanup();
  continuation = { retake: true, extend: true };
  const longSong = flashSong({ result_meta: { ...flashSong().result_meta, duration: 595 } });
  renderFlash(<FlashSongDetails showVersions song={longSong} onReuse={() => {}} />);
  expect(await screen.findByRole("radio", { name: "Ab einer Stelle neu" })).toBeTruthy();
  expect(screen.queryByRole("radio", { name: "Verlängern" })).toBeNull();
});

it("repeats an extension from the same original with a new seed", async () => {
  const request = extensionRequest(sung(), 60, 90, "[Verse]\nMore");
  const extended = sung({ id: "longer", lyrics: "[Verse]\nMore", params: { ...request, seed: 11 } });
  renderFlash(<FlashExtended song={extended} />);
  expect(screen.getByText("Verlängert ab 0:50")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Neuer Versuch mit neuem Seed" }));
  await waitFor(() => expect(requests()).toEqual([expect.objectContaining({
    seed: -1, duration: 90, lyrics: "[Verse]\nMore", flash: expect.objectContaining({ retake: { song_id: "song", seconds: 50, extend: true } }),
  })]));
});

it("shows a retake as before", () => {
  const song = sung({ params: { flash: { retake: { song_id: "older", seconds: 3 } } } });
  renderFlash(<FlashSongDetails showVersions={false} song={song} onReuse={() => {}} />);
  expect(screen.getByText("Neues Ende ab 3 s")).toBeTruthy();
  expect(screen.queryByText(/^Verlängert ab/)).toBeNull();
});

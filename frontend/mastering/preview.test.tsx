// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../flash/test-support";
import { setLang } from "../i18n.js";
import type { Song } from "../types";
import { MasterDialog } from "./MasterDialog";
import { defaultMasterOptions, type MasterTrackSettings, type SongMaster } from "./types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (...call: unknown[]) => call[0] === "master_curves" ? [] : mocks.invoke(...call), convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

const settings: MasterTrackSettings = {
  compressor: { threshold: 6, ratio: 1.5, attack_ms: 20, release_ms: 200 },
  equalizer: { low: { frequency: 100, gain: 0 }, mid: { frequency: 400, gain: 0 }, high: { frequency: 5000, gain: 0 } },
};
const finished: SongMaster = {
  id: "master", options: defaultMasterOptions, status: "done", error: null, finished_at: "2026-12-20T10:00:00Z",
  result: { options: defaultMasterOptions, way: "tracks", loudness_before: -18, loudness_after: -14 },
};
const song = (master: SongMaster = finished): Song => flashSong({ lyrics: "[Verse]\nText", params: {}, master });

/** One frame of original and preview after a rate of 1000. */
function passage() {
  const bytes = new ArrayBuffer(4 + 16);
  new DataView(bytes).setUint32(0, 1000, true);
  return Array.from(new Uint8Array(bytes));
}

const node = () => ({ start: vi.fn(), stop: vi.fn(), connect: vi.fn(), disconnect: vi.fn() });
const gain = () => ({ gain: { value: 0, setTargetAtTime: vi.fn() }, connect: vi.fn(), disconnect: vi.fn() });
let sources: ReturnType<typeof node>[], gains: ReturnType<typeof gain>[];
class Context {
  currentTime = 1;
  destination = {};
  resume = vi.fn().mockResolvedValue(undefined);
  close = vi.fn().mockResolvedValue(undefined);
  createBuffer(channels: number, frames: number) {
    const data = Array.from({ length: channels }, () => new Float32Array(frames));
    return { getChannelData: (channel: number) => data[channel] };
  }
  createBufferSource() { const created = node(); sources.push(created); return created; }
  createGain() { const created = gain(); gains.push(created); return created; }
}

/** Open mastering and start a preview whose answer waits for `answer`. */
async function preview(shown: Song) {
  let answer: (bytes: number[]) => void = () => {};
  mocks.invoke.mockImplementation((command: string) => {
    if (command === "stem_models") return Promise.resolve({ models: [{ id: "htdemucs", status: "ready" }] });
    if (command === "propose_master") return Promise.resolve({ vocals: settings, drums: settings, bass: settings, other: settings });
    if (command === "preview_master") return new Promise(resolve => { answer = resolve; });
    return Promise.resolve(undefined);
  });
  const view = renderFlash(<MasterDialog song={shown} onClose={vi.fn()} onModels={vi.fn()} />);
  const audition = await screen.findByRole<HTMLButtonElement>("button", { name: "Ausschnitt vorhören" });
  await waitFor(() => expect(audition.disabled).toBe(false));
  fireEvent.click(audition);
  await waitFor(() => expect(calls("preview_master")).toHaveLength(1));
  return { view, answer: (bytes: number[]) => answer(bytes) };
}
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args);

beforeEach(() => {
  setLang("de");
  sources = []; gains = [];
  mocks.invoke.mockReset();
  vi.stubGlobal("AudioContext", Context);
  localStorage.setItem("volume", "0.5");
});
afterEach(() => { cleanup(); vi.unstubAllGlobals(); localStorage.clear(); });

it("plays the version chosen while the passage was loading, at the player's volume", async () => {
  const { answer } = await preview(song());
  fireEvent.click(within(document.querySelector<HTMLElement>(".master-preview")!).getByRole("radio", { name: "Original" }));
  answer(passage());
  await screen.findByRole("button", { name: "Vorhören beenden" });
  const [output, before, after] = gains;
  expect([output.gain.value, before.gain.value, after.gain.value]).toEqual([.5, 1, 0]);
});

it("previews the stereo mix with A/B while the channel strips are disabled", async () => {
  const { answer } = await preview(song({ ...finished, options: { ...defaultMasterOptions, tracks: false } }));
  expect(calls("propose_master")).toHaveLength(0);
  expect(calls("preview_master")[0]).toMatchObject({ options: { tracks: false } });
  expect(screen.getByRole<HTMLFieldSetElement>("group", { name: "Mix anpassen" }).disabled).toBe(true);
  const original = within(document.querySelector<HTMLElement>(".master-preview")!).getByRole<HTMLInputElement>("radio", { name: "Original" });
  expect(original.disabled).toBe(false);
  fireEvent.click(original);
  answer(passage());
  await screen.findByRole("button", { name: "Vorhören beenden" });
  expect(gains.slice(1).map(node => node.gain.value)).toEqual([1, 0]);
});

it("shows separated input peaks during preview and clears them when it stops", async () => {
  const { answer } = await preview(song());
  const bytes = new ArrayBuffer(12 + 16 + 32);
  const view = new DataView(bytes);
  view.setUint32(0, 1000, true);
  view.setUint32(4, 0xffffffff, true);
  view.setUint32(8, 16, true);
  view.setFloat32(28, 0.5, true);
  answer(Array.from(new Uint8Array(bytes)));
  const meter = screen.getByRole("meter", { name: "Gesang · L · Spitzenpegel" });
  await waitFor(() => expect(meter.getAttribute("aria-valuetext")).toBe("-6.0 dBFS"));
  fireEvent.click(screen.getByRole("button", { name: "Vorhören beenden" }));
  expect(meter.getAttribute("aria-valuetext")).toBe("−∞ dBFS");
});

it("stops when a master begins and never starts a passage that arrives too late", async () => {
  const { view, answer } = await preview(song());
  const request = (calls("preview_master")[0] as { request: number }).request;
  view.update(<MasterDialog song={song({ ...finished, status: "separating" })} onClose={vi.fn()} onModels={vi.fn()} />);
  await waitFor(() => expect(calls("cancel_master_preview")).toEqual([{ request }]));
  answer(passage());
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(sources).toHaveLength(0);
});

it("lets the listener stop a playing passage even while a master runs", async () => {
  const { view, answer } = await preview(song());
  answer(passage());
  const stop = await screen.findByRole<HTMLButtonElement>("button", { name: "Vorhören beenden" });
  expect(stop.disabled).toBe(false);
  view.update(<MasterDialog song={song({ ...finished, status: "separating" })} onClose={vi.fn()} onModels={vi.fn()} />);
  await waitFor(() => expect(sources.every(source => source.stop.mock.calls.length === 1)).toBe(true));
  expect(screen.getByRole("button", { name: "Ausschnitt vorhören" })).toBeTruthy();
});

it("cancels the pending passage when switching away from separated tracks", async () => {
  const { answer } = await preview(song());
  const request = (calls("preview_master")[0] as { request: number }).request;
  fireEvent.click(screen.getByRole("radio", { name: "Stereosumme" }));
  await waitFor(() => expect(calls("cancel_master_preview")).toEqual([{ request }]));
  answer(passage());
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(sources).toHaveLength(0);
  fireEvent.click(screen.getByRole("radio", { name: "Getrennte Spuren" }));
  const audition = screen.getByRole<HTMLButtonElement>("button", { name: "Ausschnitt vorhören" });
  await waitFor(() => expect(audition.disabled).toBe(false));
  fireEvent.click(audition);
  await waitFor(() => expect(calls("preview_master")).toHaveLength(2));
});

it("plays the ending in place of the passage", async () => {
  const { answer } = await preview(song());
  answer(passage());
  await screen.findByRole("button", { name: "Vorhören beenden" });
  fireEvent.click(screen.getByRole("button", { name: "Ende vorhören" }));
  await waitFor(() => expect(calls("preview_master")).toHaveLength(2));
  expect(calls("preview_master").map(call => call.part)).toEqual(["loudest", "ending"]);
  expect(sources.every(source => source.stop.mock.calls.length === 1)).toBe(true);
  answer(passage());
  await screen.findByRole("button", { name: "Vorhören beenden" });
});

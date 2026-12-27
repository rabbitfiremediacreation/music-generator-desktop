// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../flash/test-support";
import { setLang, t } from "../i18n.js";
import type { Song } from "../types";
import { MasterDialog } from "./MasterDialog";
import { defaultMasterOptions, type MasterOptions, type MasterTrackSettings, type MasterTreatment } from "./types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (...call: unknown[]) => call[0] === "master_curves" ? [] : mocks.invoke(...call), convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

const settings = (ratio: number): MasterTrackSettings => ({
  compressor: { threshold: 6, ratio, attack_ms: 20, release_ms: 200 },
  equalizer: { low: { frequency: 100, gain: 0 }, mid: { frequency: 400, gain: -1 }, high: { frequency: 5000, gain: 1 } },
});
const proposal: MasterTreatment = { vocals: settings(1.5), drums: settings(1.3), bass: settings(1), other: undefined };
const song = (options: MasterOptions = defaultMasterOptions): Song => flashSong({
  lyrics: "[Verse]\nText", params: {}, master: {
    id: "master", options, status: "done", error: null, finished_at: "2026-12-20T10:00:00Z",
    result: { options, way: "tracks", loudness_before: -18, loudness_after: -14, treatment: proposal },
  },
});
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args);
const track = (name: string) => within(screen.getByText(name, { selector: "legend" }).closest("fieldset")!);
const dialog = (shown: Song) => <MasterDialog song={shown} onClose={vi.fn()} onModels={vi.fn()} />;
/** Show the dialog and wait for the treatment proposal. */
const open = async (shown: Song) => {
  const view = renderFlash(dialog(shown));
  await screen.findByText("Schlagzeug", { selector: "legend" });
  return view;
};

/** Let the backend propose `proposed`, or `null` while the song has no separated tracks. */
const serve = (proposed: MasterTreatment | null) => mocks.invoke.mockImplementation(async (command: string) => {
  if (command === "stem_models") return { models: [{ id: "htdemucs", status: "ready" }] };
  if (command === "master_style") return "rock";
  return command === "propose_master" ? proposed : song();
});

beforeEach(() => {
  setLang("de");
  mocks.invoke.mockReset();
  serve(proposal);
});
afterEach(cleanup);

it("shows the proposal and masters with the changed track only", async () => {
  await open(song());
  expect(calls("propose_master")).toEqual([{ id: "song", preset: "balanced", style: null, curve: null, styleAmount: 50 }]);
  expect(screen.getByText(/Übrige Begleitung: still/)).toBeTruthy();
  const compression = track("Schlagzeug").getByRole<HTMLButtonElement>("slider", { name: "Kompression" });
  const channel = within(compression.closest(".master-channel")!);
  const fader = channel.getByRole("slider", { name: "Schlagzeug · Mix anpassen" });
  fireEvent.change(fader, { target: { value: "1.5" } });
  expect(compression.getAttribute("aria-valuetext")).toBe("1,3:1");
  fireEvent.keyDown(compression, { key: "PageUp" });
  fireEvent.keyDown(compression, { key: "PageUp" });
  fireEvent.keyDown(compression, { key: "ArrowUp" });
  fireEvent.keyDown(channel.getByRole("slider", { name: "Tiefen" }), { key: "ArrowUp" });
  expect(track("Schlagzeug").getByText("eigene Werte")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Neu mastern" }));
  await waitFor(() => expect(calls("master_song")).toHaveLength(1));
  const { mix, treatment } = (calls("master_song")[0] as { options: MasterOptions }).options;
  expect(mix).toEqual({ ...defaultMasterOptions.mix, drums: 1.5 });
  expect(treatment).toEqual({ drums: {
    compressor: { ...settings(1.3).compressor, ratio: 2 },
    equalizer: { ...settings(1.3).equalizer, low: { frequency: 100, gain: 0.5 } },
  } });
});

it("keeps manual values of the last master and returns to the proposal on reset", async () => {
  await open(song({ ...defaultMasterOptions, treatment: { vocals: settings(3) } }));
  const vocals = track("Gesang");
  expect(vocals.getByRole("slider", { name: "Kompression" }).getAttribute("aria-valuetext")).toBe("3:1");
  fireEvent.click(vocals.getByRole("button", { name: "Vorschlag wiederherstellen" }));
  expect(track("Gesang").getByRole("slider", { name: "Kompression" }).getAttribute("aria-valuetext")).toBe("1,5:1");
  expect(track("Gesang").getByText("Vorschlag")).toBeTruthy();
});

it("asks for the proposal again when separated tracks are selected again, because the tracks may have changed", async () => {
  await open(song());
  fireEvent.click(screen.getByRole("radio", { name: "Stereosumme" }));
  fireEvent.click(screen.getByRole("radio", { name: "Getrennte Spuren" }));
  await waitFor(() => expect(calls("propose_master")).toHaveLength(2));
});

it("asks for the proposal again once a separation changes the tracks of the song", async () => {
  const view = await open(song());
  await waitFor(() => expect(calls("propose_master")).toHaveLength(1));
  view.update(dialog({ ...song(), stem_status: "done", stem_project_count: 1 }));
  await waitFor(() => expect(calls("propose_master")).toHaveLength(2));
});

it("shows a silent track as silent and keeps its stored values, which the master ignores", async () => {
  const stored = { other: settings(2) };
  await open(song({ ...defaultMasterOptions, treatment: stored }));
  await screen.findByText(/Übrige Begleitung: still/);
  expect(screen.queryByText("Übrige Begleitung", { selector: "legend" })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Neu mastern" }));
  await waitFor(() => expect(calls("master_song")).toHaveLength(1));
  expect((calls("master_song")[0] as { options: MasterOptions }).options.treatment).toEqual(stored);
});

it("drops the proposal and the preview once a master of another song evicts the tracks", async () => {
  const view = await open(song());
  await screen.findByRole("button", { name: "Ausschnitt vorhören" });
  serve(null);
  await view.client.invalidateQueries({ queryKey: ["master-proposal"] });
  await waitFor(() => expect(screen.queryByRole("button", { name: "Ausschnitt vorhören" })).toBeNull());
  expect(screen.getByText(t("master_treatment_waiting"))).toBeTruthy();
});

it("shows the proposal once a cancelled master leaves its separated tracks behind", async () => {
  serve(null);
  const view = renderFlash(dialog(song()));
  await screen.findByText(t("master_treatment_waiting"));
  serve(proposal);
  await view.client.invalidateQueries({ queryKey: ["master-proposal"] });
  await screen.findByText("Schlagzeug", { selector: "legend" });
  expect(screen.getByRole("button", { name: "Ausschnitt vorhören" })).toBeTruthy();
});

it("measures the tracks once for a dragged style strength, where it stops", async () => {
  await open(song());
  const strength = screen.getByRole<HTMLInputElement>("slider", { name: "Stilstärke" });
  await waitFor(() => expect(strength.disabled).toBe(false));
  for (let amount = 51; amount <= 80; amount++) fireEvent.change(strength, { target: { value: String(amount) } });
  expect(strength.getAttribute("aria-valuetext")).toBe("80\u00a0%");
  fireEvent.click(screen.getByRole("button", { name: "Neu mastern" }));
  await waitFor(() => expect(calls("master_song")[0]).toMatchObject({ options: { style_amount: 80 } }));
  await waitFor(() => expect(calls("propose_master")).toHaveLength(2));
  await new Promise(resolve => setTimeout(resolve, 400));
  expect(calls("propose_master").map(call => call.styleAmount)).toEqual([50, 80]);
});

/** Let the backend propose drums whose compression follows the style strength, 1.5:1 at 50 % and 1.6:1 at 60 %. */
const followStrength = (failing?: number) => mocks.invoke.mockImplementation(async (command: string, args?: { styleAmount?: number }) => {
  if (command === "stem_models") return { models: [{ id: "htdemucs", status: "ready" }] };
  if (command === "master_style") return "rock";
  if (command === "propose_master" && args?.styleAmount === failing) throw new Error("measuring failed");
  if (command === "propose_master") return { ...proposal, drums: settings(1 + (args?.styleAmount ?? 50) / 100) };
  if (command === "preview_master") return new Promise(() => {});
  return song();
});
const settle = () => new Promise(resolve => setTimeout(resolve, 400));
const strengthTo = async (amount: number) => {
  const strength = screen.getByRole<HTMLInputElement>("slider", { name: "Stilstärke" });
  await waitFor(() => expect(strength.disabled).toBe(false));
  fireEvent.change(strength, { target: { value: String(amount) } });
};

it("counts a drag back to the old strength as moving", async () => {
  followStrength();
  await open(song());
  for (const amount of [51, 50, 49, 50, 51, 50]) await strengthTo(amount);
  expect(compression("Schlagzeug").disabled).toBe(true);
  await strengthTo(65);
  await screen.findByText("Schlagzeug", { selector: "legend" });
  await settle();
  expect(calls("propose_master").map(call => call.styleAmount)).toEqual([50, 65]);
});

it("offers no retry of an old failure while the strength settles", async () => {
  followStrength(60);
  await open(song());
  await strengthTo(60);
  await screen.findByRole("button", { name: t("retry") });
  await strengthTo(65);
  await waitFor(() => expect(compression("Schlagzeug").disabled).toBe(false));
  await strengthTo(60);
  expect(screen.queryByRole("button", { name: t("retry") })).toBeNull();
  await screen.findByRole("button", { name: t("retry") });
  expect(calls("propose_master").map(call => call.styleAmount)).toEqual([50, 60, 65, 60]);
});

it("offers no stale proposal to change while the strength settles", async () => {
  followStrength();
  renderFlash(dialog(song({ ...defaultMasterOptions, treatment: { vocals: settings(3) } })));
  await screen.findByText("Schlagzeug", { selector: "legend" });
  await strengthTo(60);
  expect(compression("Schlagzeug").disabled).toBe(true);
  expect(screen.getByText(t("master_treatment_measuring"))).toBeTruthy();
  expect(track("Gesang").getByRole("slider", { name: "Kompression" }).getAttribute("aria-valuetext")).toBe("3:1");
  await waitFor(() => expect(compression("Schlagzeug").disabled).toBe(false));
  const drums = track("Schlagzeug");
  expect(drums.getByRole("slider", { name: "Kompression" }).getAttribute("aria-valuetext")).toBe("1,6:1");
  fireEvent.change(drums.getByRole("slider", { name: "Anschlag" }), { target: { value: "2" } });
  fireEvent.click(screen.getByRole("button", { name: "Neu mastern" }));
  await waitFor(() => expect(calls("master_song")).toHaveLength(1));
  const { treatment } = (calls("master_song")[0] as { options: MasterOptions }).options;
  expect(treatment).toEqual({ vocals: settings(3), drums: { ...settings(1.6), transients: { attack: 2, sustain: 0 } } });
});

it("asks once for a preset and style chosen while the strength settles", async () => {
  followStrength();
  await open(song());
  await strengthTo(60);
  fireEvent.click(screen.getByRole("radio", { name: "Druckvoll" }));
  fireEvent.change(screen.getByRole("listbox", { name: "Stilrichtung" }), { target: { value: "pop" } });
  await screen.findByText("Schlagzeug", { selector: "legend" });
  await settle();
  expect(calls("propose_master")).toEqual([
    { id: "song", preset: "balanced", style: null, curve: null, styleAmount: 50 },
    { id: "song", preset: "punchy", style: "pop", curve: null, styleAmount: 60 },
  ]);
});

it("starts the preview only once the strength has settled, and keeps it", async () => {
  vi.stubGlobal("AudioContext", class { resume = vi.fn().mockResolvedValue(undefined); close = vi.fn().mockResolvedValue(undefined); });
  followStrength();
  await open(song());
  const preview = await screen.findByRole<HTMLButtonElement>("button", { name: "Ausschnitt vorhören" });
  await strengthTo(60);
  expect(preview.disabled).toBe(true);
  await waitFor(() => expect(preview.disabled).toBe(false));
  fireEvent.click(preview);
  await waitFor(() => expect(calls("preview_master")).toHaveLength(1));
  expect(calls("preview_master")[0]).toMatchObject({ options: { style_amount: 60 } });
  await settle();
  expect(calls("cancel_master_preview")).toEqual([]);
  vi.unstubAllGlobals();
});

/** Keep the next measurement running until the test finishes or fails it. */
const holdMeasurement = () => {
  let finish!: (proposed: MasterTreatment) => void, fail!: (error: Error) => void;
  const measurement = new Promise<MasterTreatment>((resolve, reject) => { finish = resolve; fail = reject; });
  mocks.invoke.mockImplementation(async (command: string) => command === "propose_master" ? measurement : song());
  return { finish, fail };
};
/** Open the section with own vocals next to the proposal, then measure the tracks again. */
const remeasure = async () => {
  const view = await open(song({ ...defaultMasterOptions, treatment: { vocals: settings(3) } }));
  expect(screen.getByRole("button", { name: "Ausschnitt vorhören" })).toBeTruthy();
  const next = holdMeasurement();
  act(() => void view.client.invalidateQueries({ queryKey: ["master-proposal"] }));
  await screen.findByText(t("master_treatment_measuring"));
  return next;
};
const compression = (name: string) => track(name).getByRole<HTMLButtonElement>("slider", { name: "Kompression" });
const expectOnlyOwnVocals = () => {
  expect(screen.getAllByRole("group").filter(group => group.matches(".master-track"))).toHaveLength(1);
  expect(screen.queryByText(t("master_track_silent"), { exact: false })).toBeNull();
  expect(screen.queryByRole("button", { name: "Ausschnitt vorhören" })).toBeNull();
  expect(compression("Gesang").getAttribute("aria-valuetext")).toBe("3:1");
};

it("keeps the previous controls and preview in place while the tracks are measured again", async () => {
  const next = await remeasure();
  const drums = compression("Schlagzeug");
  const preview = screen.getByRole<HTMLButtonElement>("button", { name: "Ausschnitt vorhören" });
  expect(drums.disabled).toBe(true);
  expect(preview.disabled).toBe(true);
  expect(compression("Gesang").disabled).toBe(false);
  next.finish({ ...proposal, drums: settings(2) });
  await waitFor(() => expect(preview.disabled).toBe(false));
  expect(compression("Schlagzeug")).toBe(drums);
  expect(compression("Schlagzeug").getAttribute("aria-valuetext")).toBe("2:1");
  expect(screen.queryByText(t("master_treatment_measuring"))).toBeNull();
});

it("hides the old proposal and the preview after measuring again failed, until a retry succeeds", async () => {
  const next = await remeasure();
  next.fail(new Error("measuring failed"));
  const retry = await screen.findByRole("button", { name: t("retry") });
  expectOnlyOwnVocals();
  serve(proposal);
  fireEvent.click(retry);
  await screen.findByRole("button", { name: "Ausschnitt vorhören" });
  expect(compression("Schlagzeug").getAttribute("aria-valuetext")).toBe("1,3:1");
});

it.each(["running", "failed"])("keeps own values editable and resets them to no old proposal with a %s measurement", async state => {
  const next = await remeasure();
  const slider = compression("Gesang");
  slider.focus();
  if (state === "failed") {
    next.fail(new Error("measuring failed"));
    await screen.findByRole("button", { name: t("retry") });
  }
  fireEvent.keyDown(slider, { key: "End" });
  expect(compression("Gesang").getAttribute("aria-valuetext")).toBe("4:1");
  expect(document.activeElement).toBe(compression("Gesang"));
  fireEvent.click(track("Gesang").getByRole("button", { name: "Vorschlag wiederherstellen" }));
  if (state === "running") expect(compression("Gesang").disabled).toBe(true);
  else expect(screen.queryByText("Gesang", { selector: "legend" })).toBeNull();
});

it("keeps the channel controls mounted when the preset changes", async () => {
  await open(song());
  const drums = compression("Schlagzeug");
  const next = holdMeasurement();
  fireEvent.click(screen.getByRole("radio", { name: "Druckvoll" }));
  expect(compression("Schlagzeug")).toBe(drums);
  expect(drums.disabled).toBe(true);
  next.finish({ ...proposal, drums: settings(2) });
  await waitFor(() => expect(drums.getAttribute("aria-valuetext")).toBe("2:1"));
  expect(drums.disabled).toBe(false);
});

it("keeps the mixer disabled in stereo and refreshes the proposal on return to separated tracks", async () => {
  await open(song());
  const drums = compression("Schlagzeug");
  fireEvent.click(screen.getByRole("radio", { name: "Stereosumme" }));
  expect(compression("Schlagzeug")).toBe(drums);
  expect(drums.disabled).toBe(true);
  fireEvent.click(screen.getByRole("radio", { name: "Druckvoll" }));
  expect(calls("propose_master")).toHaveLength(1);
  const next = holdMeasurement();
  fireEvent.click(screen.getByRole("radio", { name: "Getrennte Spuren" }));
  await waitFor(() => expect(calls("propose_master")).toHaveLength(2));
  expect(drums.disabled).toBe(true);
  next.finish(proposal);
  await waitFor(() => expect(drums.disabled).toBe(false));
});

it("lets only the drums shape their hits, starting from the proposal", async () => {
  const shaped = { ...settings(1.3), transients: { attack: 1.5, sustain: -0.5 } };
  serve({ ...proposal, drums: shaped });
  await open(song());
  expect(track("Gesang").queryByRole("slider", { name: "Anschlag" })).toBeNull();
  const drums = track("Schlagzeug");
  expect(drums.getByRole("slider", { name: "Ausklang" }).getAttribute("aria-valuetext")).toBe("-0,5 dB");
  fireEvent.change(drums.getByRole("slider", { name: "Anschlag" }), { target: { value: "4" } });
  fireEvent.click(screen.getByRole("button", { name: "Neu mastern" }));
  await waitFor(() => expect(calls("master_song")).toHaveLength(1));
  const { treatment } = (calls("master_song")[0] as { options: MasterOptions }).options;
  expect(treatment).toEqual({ drums: { ...shaped, transients: { attack: 4, sustain: -0.5 } } });
});

it("shows neutral hits for drums proposed before transients existed", async () => {
  await open(song());
  expect(track("Schlagzeug").getByRole("slider", { name: "Anschlag" }).getAttribute("aria-valuetext")).toBe("0 dB");
});

it("keeps a proposal between half decibels on the hit controls", async () => {
  serve({ ...proposal, drums: { ...settings(1.3), transients: { attack: 0.3, sustain: -0.1 } } });
  await open(song());
  const attack = track("Schlagzeug").getByRole<HTMLInputElement>("slider", { name: "Anschlag" });
  expect(attack.value).toBe("0.3");
  expect(attack.step).toBe("0.1");
  expect(attack.getAttribute("aria-valuetext")).toBe("+0,3 dB");
  expect(track("Schlagzeug").getByRole<HTMLInputElement>("slider", { name: "Ausklang" }).value).toBe("-0.1");
});

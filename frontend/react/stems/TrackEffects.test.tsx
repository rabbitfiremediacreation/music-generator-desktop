// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang, t } from "../../i18n.js";
import type { EffectList, MasterEffect, TrackEffect, WindowChange } from "../../mastering/effect/types";
import { defaultMix, defaultTrack, type MixVersion, type StemJob, type Track } from "../../stems";
import "../i18n";
import { repairToolLabel } from "./repair-tools";
import { StemMixer } from "./StemMixer";

type Args = Record<string, unknown>;
const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (...call: unknown[]) => mocks.invoke(...call), convertFileSrc: (path: string) => path,
  Channel: class { constructor(readonly onmessage: unknown) {} },
}));

const echo: MasterEffect = { bundle: "/vst/Echo.vst3", class_id: "AB", name: "Echo", vendor: "Maker" };
const found: EffectList = { searched: true, effects: [echo], broken: [] };
const finished: TrackEffect = { ...echo, state: "b2xk", role: "layer_echo", source: "drums" };
const repaired: TrackEffect = { ...finished, source: "layer_repaired" };
const job: StemJob = {
  id: "console", status: "done", phase: "done", error: null, created_at: "", finished_at: "",
  project: { rate: 44100, channels: 2, frames: 44100, source_start_frame: 0, source_frames: 44100, roles: ["drums", "bass"],
    engine: "Demucs", engine_version: "4.0.1", backend: "cpu", original_peak: .5, track_peaks: [] },
  request: { source_id: "source", pin: { model: "htdemucs", repository: "test", revision: "rev" }, start: 0, end: null,
    name: "Console", quality: "standard", overlap: .25, outputs: ["drums", "bass"], preview: false },
  source: { id: "source", song_id: null, name: "Console", hash: "hash", audio: { rate: 44100, channels: 2, frames: 44100, peaks: [] } },
};

const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args as Args);
const send = (args: Args, channel: string, message: unknown) =>
  (args[channel] as { onmessage: (message: unknown) => void }).onmessage(message);
const windowSays = (args: Args, change: WindowChange) => send(args, "changes", change);
const button = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
const slot = (effect: string) => screen.findByRole("button", { name: `Drums · VST3 effect: ${effect}` });
const choice = () => screen.findByRole<HTMLSelectElement>("combobox", { name: "VST3 effect" });
const dialog = () => screen.queryByRole("dialog", { name: "VST3 effect · Drums" });
const click = (name: string | RegExp) => fireEvent.click(button(name));

/** Answer the commands of the mixer. `answers` replaces single ones. */
function backend(answers: Record<string, (args: Args) => unknown> = {}, enabled = true) {
  const usual: typeof answers = {
    get_settings: () => ({ export_formats: ["wav"], labs_vst3: enabled }), stem_mixes: () => [], stem_exports: () => [],
    master_effects: () => found, stem_track_effects: () => [],
    stem_open_effect: ({ changes }) => { windowSays({ changes }, "opened"); return "bmV3"; },
    stem_apply_effect: ({ source, effect }) => ({ ...effect as MasterEffect, role: "layer_new", source }),
    stem_save_mix: ({ name, mix }) => ({ id: "saved", name, mix, updated_at: "" }),
  };
  mocks.invoke.mockImplementation(async (command: string, args: Args) => (answers[command] ?? usual[command])?.(args) ?? null);
}
/** A saved version in which the drums play `effect`. */
const saved = (effect: TrackEffect, more: Record<string, (args: Args) => unknown> = {}) => ({
  stem_track_effects: () => [effect],
  stem_mixes: (): MixVersion[] => [{ id: "version", name: "Version", updated_at: "", mix: {
    ...defaultMix(job.project!), tracks: [{ ...defaultTrack("drums"), replacement: effect.role }, defaultTrack("bass")],
  } }],
  ...more,
});
const mount = (project = job) => render(<QueryClientProvider client={new QueryClient()}>
  <StemMixer job={project} onBack={vi.fn()} onClose={vi.fn()} />
</QueryClientProvider>);
/** Save the mix and tell what the drums play in it. */
async function drums() {
  const before = calls("stem_save_mix").length;
  fireEvent.click(screen.getByRole("button", { name: t("save"), hidden: true }));
  await waitFor(() => expect(calls("stem_save_mix")).toHaveLength(before + 1));
  return (calls("stem_save_mix").at(-1)!.mix as { tracks: Track[] }).tracks[0].replacement;
}
const strip = async () => within(await screen.findByRole("region", { name: "01 Drums" }));

beforeEach(() => { setLang("en"); mocks.invoke.mockReset(); });
afterEach(cleanup);

it("sends the whole track through the effect once its window has closed, as one undoable step", async () => {
  backend();
  mount();
  fireEvent.click(await slot("No effect"));
  fireEvent.change(await choice(), { target: { value: "0" } });
  click("Open window");
  await slot("Echo");
  expect(dialog()).toBeNull();
  expect(calls("stem_open_effect")).toEqual([expect.objectContaining({ id: "console", source: "drums", effect: echo })]);
  expect(calls("stem_apply_effect")).toEqual([expect.objectContaining({ id: "console", source: "drums", effect: { ...echo, state: "bmV3" } })]);
  expect(await drums()).toBe("layer_new");
  click(t("stem_undo"));
  await slot("No effect");
  expect(await drums()).toBeUndefined();
  click(t("stem_redo"));
  await slot("Echo");
});

it("shows the progress and keeps the old result when rendering is cancelled or fails", async () => {
  let fail = (_: Error) => {};
  backend(saved(finished, { stem_apply_effect: () => new Promise((_, reject) => { fail = reject; }), stop_master_effect: () => fail(new Error("cancelled")) }));
  mount();
  fireEvent.click(await slot("Echo"));
  await choice();
  click("Open window");
  const progress = await screen.findByRole<HTMLProgressElement>("progressbar", { name: "Rendering the effect…" });
  act(() => send(calls("stem_apply_effect")[0], "progress", 40));
  expect(progress.value).toBe(40);
  click(t("cancel"));
  await waitFor(() => expect(button("Render track").disabled).toBe(false));
  expect(within(dialog()!).queryByRole("alert")).toBeNull();
  click("Render track");
  await waitFor(() => expect(calls("stem_apply_effect")).toHaveLength(2));
  act(() => fail(new Error("effect_crashed")));
  expect((await within(dialog()!).findByRole("alert")).textContent).toContain(t("effect_crashed"));
  click(t("desktop_close"));
  expect(await drums()).toBe("layer_echo");
});

it("renders nothing when the window closes with the settings the track already has or never opened", async () => {
  let close = (_: string | null) => {};
  backend(saved(finished, { stem_open_effect: () => new Promise(resolve => { close = resolve; }), stop_master_effect: () => close(null) }));
  mount();
  fireEvent.click(await slot("Echo"));
  await choice();
  click("Open window");
  await waitFor(() => expect(calls("stem_open_effect")).toHaveLength(1));
  expect(calls("stem_open_effect")[0]).toMatchObject({ source: "drums", effect: { ...echo, state: "b2xk" } });
  act(() => windowSays(calls("stem_open_effect")[0], "opened"));
  act(() => close("b2xk"));
  await waitFor(() => expect(button("Open window")).toBeTruthy());
  click("Open window");
  await waitFor(() => expect(calls("stem_open_effect")).toHaveLength(2));
  click(t("cancel"));
  await waitFor(() => expect(button("Open window")).toBeTruthy());
  expect(calls("stem_apply_effect")).toEqual([]);
});

it("brings the repair back when the effect is removed, also while the switch is off", async () => {
  backend(saved(repaired), false);
  mount();
  fireEvent.click(await slot("Echo"));
  expect(screen.getByText(t("stem_effect_off"))).toBeTruthy();
  fireEvent.change(await choice(), { target: { value: "-1" } });
  click("Remove effect");
  await waitFor(() => expect(dialog()).toBeNull());
  expect(await drums()).toBe("layer_repaired");
  expect(calls("master_effects")).toEqual([]);
});

it("repairs the dry track and renders its effect again with the same settings", async () => {
  backend(saved(finished, {
    stem_spectral_preview: () => ({ width: 2, height: 2, levels: [0, 32, 96, 255], min_hz: 20, max_hz: 22050, bin_hz: 22 }),
    stem_repair_spectrum: () => ({ role: "layer_repaired", name: "Drums" }),
  }));
  mount();
  await slot("Echo");
  const label = t(repairToolLabel("spectral_filter"));
  await waitFor(() => expect(screen.getAllByRole("button", { name: label, hidden: true })).toHaveLength(2));
  fireEvent.click(screen.getAllByRole("button", { name: label, hidden: true })[0]);
  const apply = await screen.findByRole<HTMLButtonElement>("button", { name: t("stem_repair_whole_apply") });
  await waitFor(() => expect(apply.disabled).toBe(false));
  fireEvent.click(apply);
  await waitFor(() => expect(calls("stem_apply_effect")).toEqual([
    expect.objectContaining({ source: "layer_repaired", effect: { ...echo, state: "b2xk" } }),
  ]));
  expect(calls("stem_repair_spectrum")).toEqual([expect.objectContaining({ role: "drums" })]);
  await waitFor(() => expect(dialog()).toBeNull());
  expect(await drums()).toBe("layer_new");
});

it("says why the effect of a track cannot be changed and hides what would need it again", async () => {
  backend(saved(repaired, { master_effects: () => ({ ...found, effects: [] }) }));
  mount();
  await slot("Echo");
  expect(await screen.findByText(t("stem_effect_gone"))).toBeTruthy();
  const channel = await strip();
  for (const text of ["stem_replace_track", "stem_restore_track", repairToolLabel("spectral")]) {
    expect(channel.queryByRole("button", { name: t(text), hidden: true })).toBeNull();
  }
  expect(await drums()).toBe("layer_echo");
});

it("offers no effect while the switch is off or the system has none", async () => {
  backend({}, false);
  mount();
  await strip();
  await waitFor(() => expect(calls("get_settings")).not.toEqual([]));
  expect(screen.queryByText(/VST3/)).toBeNull();
  expect(calls("master_effects")).toEqual([]);
  cleanup();
  backend({ master_effects: () => { throw new Error("effect_unavailable"); } });
  mount();
  await strip();
  await waitFor(() => expect(calls("master_effects")).toHaveLength(1));
  expect(screen.queryByText(/VST3/)).toBeNull();
});

it("clears unused results after the last save, once the mixer is closed", async () => {
  let store = () => {};
  backend({ stem_save_mix: ({ name, mix }) => new Promise(resolve => { store = () => resolve({ id: "saved", name, mix, updated_at: "" }); }) });
  const view = mount();
  await strip();
  await drums();
  view.unmount();
  await act(async () => {});
  expect(calls("stem_clean_effects")).toEqual([]);
  await act(async () => store());
  await waitFor(() => expect(calls("stem_clean_effects")).toEqual([{ id: "console" }]));
});

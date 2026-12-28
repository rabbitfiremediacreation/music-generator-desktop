// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../../flash/test-support";
import { setLang } from "../../i18n.js";
import { MasterDialog } from "../MasterDialog";
import { defaultMasterOptions, type SongMaster } from "../types";
import type { EffectList, MasterEffect, WindowChange } from "./types";

type Args = Record<string, unknown>;
const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (...call: unknown[]) => mocks.invoke(...call), convertFileSrc: (path: string) => path,
  Channel: class { constructor(public onmessage: unknown) {} },
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

const tape: MasterEffect = { bundle: "/vst/Tape.vst3", class_id: "AB", name: "Tape", vendor: "Maker" };
const found: EffectList = { searched: true, effects: [tape], broken: [{ bundle: "/vst/Licence.vst3", problem: "hung" }] };
const nothing: EffectList = { searched: false, effects: [], broken: [] };
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args as Args);
const button = (name: string) => screen.getByRole<HTMLButtonElement>("button", { name });
const choice = () => screen.getByRole<HTMLSelectElement>("combobox", { name: "VST3-Effekt" });
const mastered = (effect?: string): SongMaster => ({
  id: "master", options: defaultMasterOptions, effect, status: "done", error: null, finished_at: "2026-12-26T10:00:00Z",
  result: { options: defaultMasterOptions, way: "stereo", loudness_before: -18, loudness_after: -14, effect },
});

/** Answer the commands of the dialog. `answers` replaces single ones. */
function backend(answers: Record<string, (args: Args) => unknown> = {}, enabled = true) {
  const usual: typeof answers = {
    get_settings: () => ({ labs_vst3: enabled }), stem_models: () => ({ models: [] }), master_curves: () => [], master_effects: () => found,
  };
  mocks.invoke.mockImplementation(async (command: string, args: Args) => (answers[command] ?? usual[command])?.(args) ?? null);
}
const open = async (master?: SongMaster) => {
  const view = renderFlash(<MasterDialog song={flashSong({ master })} onClose={vi.fn()} />);
  await waitFor(() => expect(button(master ? "Neu mastern" : "Mastern").disabled).toBe(false));
  return view;
};

beforeEach(() => { setLang("de"); mocks.invoke.mockReset(); backend(); });
afterEach(cleanup);

it("asks for no effect while its switch is off", async () => {
  backend({}, false);
  await open();
  await waitFor(() => expect(calls("get_settings")).toHaveLength(1));
  expect(screen.queryByText("VST3-Effekt")).toBeNull();
  expect(calls("master_effects")).toEqual([]);
});

it("searches only on a click", async () => {
  backend({ master_effects: () => nothing, search_master_effects: () => found });
  await open();
  fireEvent.click(await screen.findByRole("button", { name: "Nach Effekten suchen" }));
  await waitFor(() => expect([...choice().options].map(option => option.text)).toEqual(["Kein Effekt", "Tape · Maker"]));
  expect(calls("search_master_effects")).toHaveLength(1);
  expect(button("Neu suchen")).toBeTruthy();
});

it("masters with the last settings from the window of the effect, even on a click right after it closed", async () => {
  let close = (_: string) => {};
  backend({ open_master_effect: () => new Promise(resolve => { close = resolve; }), stop_master_effect: () => close("bGFzdA==") });
  await open();
  await waitFor(choice);
  fireEvent.change(choice(), { target: { value: "0" } });
  fireEvent.click(button("Fenster öffnen"));
  expect(screen.getByText(/Plug-in wird geladen/)).toBeTruthy();
  expect(button("Mastern").disabled).toBe(true);
  await waitFor(() => expect(calls("open_master_effect")).toHaveLength(1));
  const [{ changes, ...sent }] = calls("open_master_effect");
  expect(sent).toMatchObject({ id: "song", effect: tape });
  const { onmessage } = changes as { onmessage: (change: WindowChange) => void };
  act(() => { onmessage("opened"); onmessage("silent"); onmessage({ settings: "Zmlyc3Q=" }); });
  expect(screen.getByText(/Das Fenster ist offen/)).toBeTruthy();
  expect(screen.getByText(/lässt sich gerade nicht abspielen/)).toBeTruthy();
  fireEvent.click(button("Fenster schließen"));
  await waitFor(() => {
    expect(button("Mastern").disabled).toBe(false);
    fireEvent.click(button("Mastern"));
  });
  expect(calls("stop_master_effect")).toEqual([{ request: sent.request }]);
  await waitFor(() => expect(calls("master_song")).toEqual([expect.objectContaining({ effect: { ...tape, state: "bGFzdA==" } })]));
});

it("keeps the last settings of an effect that crashes and says so", async () => {
  backend({ open_master_effect: ({ changes }) => {
    (changes as { onmessage: (change: WindowChange) => void }).onmessage({ settings: "Zmlyc3Q=" });
    throw new Error("effect_crashed");
  } });
  await open();
  await waitFor(choice);
  fireEvent.change(choice(), { target: { value: "0" } });
  fireEvent.click(button("Fenster öffnen"));
  expect(await screen.findByText(/Das Plug-in ist abgestürzt/)).toBeTruthy();
  fireEvent.click(button("Mastern"));
  await waitFor(() => expect(calls("master_song")[0]).toMatchObject({ effect: { ...tape, state: "Zmlyc3Q=" } }));
});

it("closes the window with the dialog", async () => {
  backend({ open_master_effect: () => new Promise(() => {}) });
  const view = await open();
  await waitFor(choice);
  fireEvent.change(choice(), { target: { value: "0" } });
  fireEvent.click(button("Fenster öffnen"));
  await waitFor(() => expect(calls("open_master_effect")).toHaveLength(1));
  view.unmount();
  expect(calls("stop_master_effect")).toEqual([{ request: calls("open_master_effect")[0].request }]);
});

it("names a broken plug-in with its reason and checks only that one again", async () => {
  backend({ check_master_effect: () => ({ ...found, broken: [] }) });
  await open();
  expect(await screen.findByText("Nicht nutzbare Plug-ins (1)")).toBeTruthy();
  expect(screen.getByText(/hat nicht mehr reagiert/)).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Erneut prüfen: Licence.vst3" }));
  await waitFor(() => expect(screen.queryByText(/Nicht nutzbare Plug-ins/)).toBeNull());
  expect(calls("check_master_effect")).toEqual([expect.objectContaining({ bundle: "/vst/Licence.vst3" })]);
  expect(calls("search_master_effects")).toEqual([]);
});

it("starts with the effect of the last master and names it in the result", async () => {
  const stored = { ...tape, state: "c3RhdGU=" };
  backend({ chosen_master_effect: () => stored });
  await open(mastered("Tape"));
  expect(screen.getByText(/VST3-Effekt: Tape/)).toBeTruthy();
  fireEvent.click(button("Neu mastern"));
  await waitFor(() => expect(calls("master_song")[0]).toMatchObject({ effect: stored }));
});

it("never masters without an effect it could not load", async () => {
  backend({ chosen_master_effect: () => { throw new Error("broken"); } });
  renderFlash(<MasterDialog song={flashSong({ master: mastered("Tape") })} onClose={vi.fn()} />);
  await waitFor(() => expect(calls("chosen_master_effect")).toHaveLength(1));
  expect(button("Neu mastern").disabled).toBe(true);
});

it.each([[true, "Tape (nicht gefunden)"], [false, "Tape · Maker"]])("lets a missing effect be removed (switch on: %s)", async (enabled, label) => {
  backend({ chosen_master_effect: () => ({ ...tape, bundle: "/vst/Gone.vst3" }), master_effects: () => found }, enabled);
  await open(mastered("Tape"));
  await waitFor(() => expect(choice().selectedOptions[0].text).toBe(label));
  expect(screen.queryByRole("button", { name: "Fenster öffnen" })).toBeNull();
  expect(screen.queryByText(/VST3-Effekte sind ausgeschaltet/) === null).toBe(enabled);
  fireEvent.change(choice(), { target: { value: "-1" } });
  fireEvent.click(button("Neu mastern"));
  await waitFor(() => expect(calls("master_song")[0].effect).toBeUndefined());
  expect(calls("master_song")).toHaveLength(1);
});

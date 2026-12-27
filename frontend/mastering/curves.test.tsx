// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../flash/test-support";
import { I18N, setLang } from "../i18n.js";
import type { Filter, Song, SongPage } from "../types";
import { MasterDialog } from "./MasterDialog";
import { defaultMasterOptions, type CurveFile, type CurveProgress, type MasterCurve, type MasterOptions } from "./types";

type Args = Record<string, unknown> & { progress?: { report: (progress: CurveProgress) => void } };
const mocks = vi.hoisted(() => ({ invoke: vi.fn(), confirm: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class { constructor(readonly report: unknown) {} },
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: mocks.confirm }));

let curves: MasterCurve[];
let create: (args: Args) => Promise<MasterCurve>;
let library: (args: Args) => Promise<SongPage>;
const other = flashSong({ id: "other", title: "Quay" });
const midi = flashSong({ id: "midi", title: "Score", output_kind: "midi" });
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args as Args);
const style = (name: string) => screen.getByRole<HTMLOptionElement>("option", { name });
const chooseStyle = (name: string) => fireEvent.change(screen.getByRole("listbox", { name: "Stilrichtung" }), { target: { value: style(name).value } });
const button = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
const type = (name: string, value: string) => fireEvent.change(screen.getByLabelText(name), { target: { value } });

async function open(options: MasterOptions = defaultMasterOptions) {
  const song: Song = flashSong({ master: { id: "master", options, status: "done", error: null, finished_at: null, result: null } });
  const view = renderFlash(<MasterDialog song={song} onClose={vi.fn()} />);
  await screen.findByRole("radio", { name: "Getrennte Spuren" });
  fireEvent.click(button("Eigene Kurven"));
  expect(screen.getByRole("dialog", { name: "Eigene Kurven" })).toBeTruthy();
  await screen.findByLabelText("Quay A");
  return view;
}

beforeEach(() => {
  setLang("de");
  curves = [{ id: "mine", name: "Trip-Hop", width: false }];
  create = async args => {
    const curve = { id: "new", name: String(args.name), width: true };
    curves = [...curves, curve];
    return curve;
  };
  library = async args => {
    const songs = (args.filter as Filter).recorded ? [flashSong(), other] : [midi, flashSong(), other];
    return { songs, total: songs.length };
  };
  mocks.confirm.mockReset().mockResolvedValue(true);
  mocks.invoke.mockReset().mockImplementation(async (command: string, args: Args) => {
    switch (command) {
      case "stem_models": return { models: [{ id: "htdemucs", status: "ready" }] };
      case "master_style": return "neutral";
      case "master_curves": return curves;
      case "list_song_page": return library(args);
      case "pick_master_curve_files": return [{ id: "key", name: "reference.flac" }];
      case "create_master_curve": return create(args);
      case "rename_master_curve": curves = curves.map(curve => ({ ...curve, name: String(args.name) })); return null;
      case "delete_master_curve": curves = curves.filter(curve => curve.id !== args.id); return null;
      default: return null;
    }
  });
});
afterEach(cleanup);

it("keeps the strength and the low end adjustable with an own curve", async () => {
  await open();
  chooseStyle("Trip-Hop (eigene Kurve)");
  for (const [name, value] of [["Stilstärke", 80], ["Tiefbass-Kontrolle", 30]] as const) {
    const slider = screen.getByRole<HTMLInputElement>("slider", { name });
    expect(slider.disabled).toBe(false);
    fireEvent.change(slider, { target: { value } });
  }
  fireEvent.click(button("Mastern"));
  await waitFor(() => expect(calls("master_song")[0]).toMatchObject({ options: { curve: { id: "mine" }, style_amount: 80, low_end: 30 } }));
});

it("offers an own curve like a style, with its strength", async () => {
  await open();
  const strength = screen.getByRole<HTMLInputElement>("slider", { name: "Stilstärke" });
  await waitFor(() => expect(strength.disabled).toBe(true));
  chooseStyle("Trip-Hop (eigene Kurve)");
  expect(style("Trip-Hop (eigene Kurve)").selected).toBe(true);
  expect(strength.disabled).toBe(false);
  fireEvent.click(button("Mastern"));
  await waitFor(() => expect(calls("master_song")[0]).toMatchObject({ options: { style: null, curve: { id: "mine" }, style_amount: 50 } }));
  chooseStyle("Pop");
  fireEvent.click(button("Mastern"));
  await waitFor(() => expect(calls("master_song")[1]).toMatchObject({ options: { style: "pop", curve: null } }));
});

it("computes a curve from library songs and files and chooses it", async () => {
  await open();
  expect(screen.queryByLabelText("Score A")).toBeNull();
  expect(button("Kurve berechnen").disabled).toBe(true);
  fireEvent.click(screen.getByLabelText("Harbour A"));
  fireEvent.click(screen.getByLabelText("Quay A"));
  fireEvent.click(screen.getByLabelText("Harbour A"));
  fireEvent.click(button("Dateien hinzufügen …"));
  await screen.findByText("reference.flac");
  expect(screen.getByText("2 von höchstens 20 Songs gewählt")).toBeTruthy();
  type("Name der Kurve", "Nacht");
  fireEvent.click(button("Kurve berechnen"));
  await waitFor(() => expect(style("Nacht (eigene Kurve mit Breite)").selected).toBe(true));
  expect(calls("create_master_curve")[0]).toMatchObject({ name: "Nacht", songs: ["other"], files: ["key"] });
  expect(screen.queryByText("reference.flac")).toBeNull();
});

it("shows the progress and keeps the choice after a cancellation", async () => {
  let stop = (_: unknown) => {};
  create = args => new Promise((_, reject) => { args.progress!.report({ done: 1, total: 2 }); stop = reject; });
  const view = await open();
  fireEvent.click(screen.getByLabelText("Quay A"));
  type("Name der Kurve", "Nacht");
  fireEvent.click(button("Kurve berechnen"));
  await screen.findByText("Song 2 von 2 wird gemessen …");
  expect(button("Mastern").disabled).toBe(true);
  expect(button("Berechnung abbrechen").closest("details")).toBeNull();
  fireEvent.click(button("Berechnung abbrechen"));
  stop("Operation cancelled");
  await waitFor(() => expect(button("Kurve berechnen").disabled).toBe(false));
  expect(screen.queryByRole("alert")).toBeNull();
  fireEvent.click(button("Kurve berechnen"));
  await screen.findByText("Song 2 von 2 wird gemessen …");
  view.unmount();
  const [first, second] = calls("create_master_curve").map(args => Number(args.request));
  expect(second).toBeGreaterThan(first);
  expect(calls("cancel_master_curve")).toEqual([{ request: first }, { request: second }]);
});

it("explains why a curve could not be computed", async () => {
  create = async () => { throw "master_curve_name_taken"; };
  await open();
  fireEvent.click(screen.getByLabelText("Quay A"));
  type("Name der Kurve", "Trip-Hop");
  fireEvent.click(button("Kurve berechnen"));
  expect((await screen.findByRole("alert")).textContent).toMatch(/heißt schon so/);
});

it("masters only with the new curve once it is computed", async () => {
  let finish = (_: MasterCurve) => {};
  create = () => new Promise(resolve => { finish = resolve; });
  await open();
  fireEvent.click(screen.getByLabelText("Quay A"));
  type("Name der Kurve", "Nacht");
  fireEvent.click(button("Kurve berechnen"));
  await waitFor(() => expect(button("Mastern").disabled).toBe(true));
  await waitFor(() => expect(calls("create_master_curve")).toHaveLength(1));
  curves = [...curves, { id: "new", name: "Nacht", width: true }];
  finish({ id: "new", name: "Nacht", width: true });
  await waitFor(() => expect(button("Mastern").disabled).toBe(false));
  fireEvent.click(button("Mastern"));
  await waitFor(() => expect(calls("master_song")[0]).toMatchObject({ options: { curve: { id: "new" } } }));
});

it("knows of a measurement from the click on, before the dialog is drawn again", async () => {
  create = () => new Promise(() => {});
  const view = await open();
  fireEvent.click(screen.getByLabelText("Quay A"));
  type("Name der Kurve", "Nacht");
  const compute = button("Kurve berechnen"), master = button("Mastern");
  act(() => { compute.click(); compute.click(); master.click(); view.unmount(); });
  expect(calls("cancel_master_curve")).toHaveLength(1);
  await waitFor(() => expect(calls("create_master_curve")).toHaveLength(1));
  expect(calls("cancel_master_curve")[0]).toEqual({ request: calls("create_master_curve")[0].request });
  expect(calls("master_song")).toHaveLength(0);
});

it("tells an own curve from the style of the same name", async () => {
  curves = [{ id: "mine", name: "Pop", width: false }];
  await open();
  chooseStyle("Pop (eigene Kurve)");
  expect(style("Pop").selected).toBe(false);
  expect(screen.getByText("Pop (eigene Kurve)")).toBeTruthy();
});

it("tells which curves bring the width of their songs along", async () => {
  curves = [{ id: "wide", name: "Nacht", width: true }, { id: "old", name: "Kai", width: false }];
  await open();
  expect(style("Nacht (eigene Kurve mit Breite)").value).toBe("wide");
  expect(style("Kai (eigene Kurve)").value).toBe("old");
  const row = (name: string) => button(`Umbenennen: ${name}`).closest("li")!;
  expect(within(row("Nacht")).getByText("mit Breite")).toBeTruthy();
  expect(within(row("Kai")).queryByText("mit Breite")).toBeNull();
});

it("forgets a file whose choice was not drawn before the dialog closed", async () => {
  const view = await open();
  let choose = (_: CurveFile[]) => {};
  mocks.invoke.mockImplementationOnce(() => new Promise(resolve => { choose = resolve; }));
  fireEvent.click(button("Dateien hinzufügen …"));
  await waitFor(() => expect(calls("pick_master_curve_files")).toHaveLength(1));
  await act(async () => {
    choose([{ id: "early", name: "early.wav" }]);
    for (let turn = 0; turn < 20; turn++) await Promise.resolve();
    expect(screen.queryByText("early.wav")).toBeNull();
    view.unmount();
  });
  expect(calls("release_master_curve_files")).toEqual([{ files: ["early"] }]);
});

it("forgets files that were removed, left behind or chosen too late", async () => {
  const view = await open();
  fireEvent.click(button("Dateien hinzufügen …"));
  await screen.findByText("reference.flac");
  fireEvent.click(button("Löschen: reference.flac"));
  expect(calls("release_master_curve_files")).toEqual([{ files: ["key"] }]);
  fireEvent.click(button("Dateien hinzufügen …"));
  await screen.findByText("reference.flac");
  let choose = (_: CurveFile[]) => {};
  mocks.invoke.mockImplementationOnce(() => new Promise(resolve => { choose = resolve; }));
  fireEvent.click(button("Dateien hinzufügen …"));
  await waitFor(() => expect(calls("pick_master_curve_files")).toHaveLength(3));
  view.unmount();
  expect(calls("release_master_curve_files")).toHaveLength(2);
  choose([{ id: "late", name: "late.wav" }]);
  await waitFor(() => expect(calls("release_master_curve_files")[2]).toEqual({ files: ["late"] }));
});

it("shows when the library cannot be read and tries again", async () => {
  await open();
  const working = library;
  library = async () => { throw "database is locked"; };
  type("Songs der Bibliothek suchen", "quay");
  const alert = await screen.findByRole("alert", {}, { timeout: 5_000 });
  library = working;
  fireEvent.click(within(alert).getByRole("button"));
  await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
  expect(calls("list_song_page").at(-1)).toMatchObject({ filter: { q: "quay", recorded: true } });
});

it("renames a curve in place", async () => {
  await open({ ...defaultMasterOptions, curve: { id: "mine" } });
  fireEvent.click(button("Umbenennen: Trip-Hop"));
  fireEvent.change(screen.getByDisplayValue("Trip-Hop"), { target: { value: "Nacht" } });
  fireEvent.click(button("Speichern"));
  await waitFor(() => expect(style("Nacht (eigene Kurve)").selected).toBe(true));
  expect(calls("rename_master_curve")).toEqual([{ id: "mine", name: "Nacht" }]);
});

it("deletes a curve only after a question and never swaps it for a style", async () => {
  mocks.confirm.mockResolvedValueOnce(false);
  await open({ ...defaultMasterOptions, curve: { id: "mine" } });
  fireEvent.click(button("Löschen: Trip-Hop"));
  await waitFor(() => expect(button("Löschen: Trip-Hop").disabled).toBe(false));
  expect(calls("delete_master_curve")).toHaveLength(0);
  fireEvent.click(button("Löschen: Trip-Hop"));
  await waitFor(() => expect(style("Gelöschte Kurve").selected).toBe(true));
  mocks.invoke.mockRejectedValueOnce("master_curve_unknown");
  fireEvent.click(button("Mastern"));
  expect((await screen.findByRole("alert")).textContent).toMatch(/gibt es nicht mehr/);
  expect(calls("master_song")[0]).toMatchObject({ options: { curve: { id: "mine" } } });
});

it("has every text in every language", () => {
  const keys = Object.keys(I18N.en).filter(key => key.startsWith("master_curve"));
  expect(keys.length).toBeGreaterThan(20);
  for (const [language, texts] of Object.entries(I18N)) expect(keys.filter(key => !(key in (texts as object))), language).toEqual([]);
});

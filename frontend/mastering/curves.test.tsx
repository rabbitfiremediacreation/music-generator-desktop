// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../flash/test-support";
import { I18N, setLang } from "../i18n.js";
import type { Song } from "../types";
import { MasterDialog } from "./MasterDialog";
import { defaultMasterOptions, type CurveProgress, type MasterCurve, type MasterOptions } from "./types";

type Args = Record<string, unknown> & { progress?: { report: (progress: CurveProgress) => void } };
const mocks = vi.hoisted(() => ({ invoke: vi.fn(), confirm: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class { constructor(readonly report: unknown) {} },
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: mocks.confirm }));

let curves: MasterCurve[];
let create: (args: Args) => Promise<MasterCurve>;
const other = flashSong({ id: "other", title: "Quay" });
const midi = flashSong({ id: "midi", title: "Score", output_kind: "midi" });
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args as Args);
const radio = (name: string) => screen.getByRole<HTMLInputElement>("radio", { name });
const button = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
const type = (name: string, value: string) => fireEvent.change(screen.getByLabelText(name), { target: { value } });

async function open(options: MasterOptions = defaultMasterOptions) {
  const song: Song = flashSong({ master: { id: "master", options, status: "done", error: null, finished_at: null, result: null } });
  const view = renderFlash(<MasterDialog song={song} onClose={vi.fn()} />);
  await screen.findByRole("radio", { name: "Getrennte Spuren" });
  fireEvent.click(screen.getByText("Eigene Kurven"));
  await screen.findByLabelText("Quay A");
  return view;
}

beforeEach(() => {
  setLang("de");
  curves = [{ id: "mine", name: "Trip-Hop" }];
  create = async args => {
    const curve = { id: "new", name: String(args.name) };
    curves = [...curves, curve];
    return curve;
  };
  mocks.confirm.mockReset().mockResolvedValue(true);
  mocks.invoke.mockReset().mockImplementation(async (command: string, args: Args) => {
    switch (command) {
      case "stem_models": return { models: [{ id: "htdemucs", status: "ready" }] };
      case "master_style": return "neutral";
      case "master_curves": return curves;
      case "list_song_page": return { songs: [flashSong(), other, midi], total: 3 };
      case "pick_master_curve_files": return [{ id: "key", name: "reference.flac" }];
      case "create_master_curve": return create(args);
      case "rename_master_curve": curves = curves.map(curve => ({ ...curve, name: String(args.name) })); return null;
      case "delete_master_curve": curves = curves.filter(curve => curve.id !== args.id); return null;
      default: return null;
    }
  });
});
afterEach(cleanup);

it("offers an own curve like a style, with its strength", async () => {
  await open();
  const strength = screen.getByRole<HTMLInputElement>("slider", { name: "Stilstärke" });
  await waitFor(() => expect(strength.disabled).toBe(true));
  fireEvent.click(radio("Trip-Hop"));
  expect(radio("Trip-Hop").checked).toBe(true);
  expect(strength.disabled).toBe(false);
  fireEvent.click(button("Mastern"));
  await waitFor(() => expect(calls("master_song")[0]).toMatchObject({ options: { style: null, curve: { id: "mine" }, style_amount: 50 } }));
  fireEvent.click(radio("Pop"));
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
  await waitFor(() => expect(radio("Nacht").checked).toBe(true));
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
  fireEvent.click(button("Abbrechen"));
  expect(calls("cancel_master_curve")).toHaveLength(1);
  stop("Operation cancelled");
  await waitFor(() => expect(button("Kurve berechnen").disabled).toBe(false));
  expect(screen.queryByRole("alert")).toBeNull();
  fireEvent.click(button("Kurve berechnen"));
  await screen.findByText("Song 2 von 2 wird gemessen …");
  view.unmount();
  expect(calls("cancel_master_curve")).toHaveLength(2);
});

it("explains why a curve could not be computed", async () => {
  create = async () => { throw "master_curve_name_taken"; };
  await open();
  fireEvent.click(screen.getByLabelText("Quay A"));
  type("Name der Kurve", "Trip-Hop");
  fireEvent.click(button("Kurve berechnen"));
  expect((await screen.findByRole("alert")).textContent).toMatch(/heißt schon so/);
});

it("renames a curve in place", async () => {
  await open({ ...defaultMasterOptions, curve: { id: "mine" } });
  fireEvent.click(button("Umbenennen: Trip-Hop"));
  fireEvent.change(screen.getByDisplayValue("Trip-Hop"), { target: { value: "Nacht" } });
  fireEvent.click(button("Speichern"));
  await waitFor(() => expect(radio("Nacht").checked).toBe(true));
  expect(calls("rename_master_curve")).toEqual([{ id: "mine", name: "Nacht" }]);
});

it("deletes a curve only after a question and never swaps it for a style", async () => {
  mocks.confirm.mockResolvedValueOnce(false);
  await open({ ...defaultMasterOptions, curve: { id: "mine" } });
  fireEvent.click(button("Löschen: Trip-Hop"));
  await waitFor(() => expect(button("Löschen: Trip-Hop").disabled).toBe(false));
  expect(calls("delete_master_curve")).toHaveLength(0);
  fireEvent.click(button("Löschen: Trip-Hop"));
  await waitFor(() => expect(radio("Gelöschte Kurve").checked).toBe(true));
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

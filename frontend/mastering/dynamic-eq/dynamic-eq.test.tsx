// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../../flash/test-support";
import { setLang } from "../../i18n.js";
import { MasterDialog } from "../MasterDialog";
import { defaultMasterOptions, type MasterDynamicEq } from "../types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (...call: unknown[]) => call[0] === "master_curves" ? [] : mocks.invoke(...call), convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

const band = { frequency: 3200, q: 1, threshold: -8.5, reduction: 3 };
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args);
const button = (name: string) => screen.getByRole<HTMLButtonElement>("button", { name });
const slider = (name: string) => screen.getByRole<HTMLInputElement>("slider", { name });
const sent = async () => {
  fireEvent.click(button("Mastern"));
  await waitFor(() => expect(calls("master_song")).toHaveLength(1));
  return calls("master_song")[0].options;
};
const area = () => screen.getByText("Erweitert").closest("details")!;

/** Opens the dialog of a song, with separated tracks unless `status` says otherwise. */
async function open({ proposal = {}, status = "ready", saved }: { proposal?: MasterDynamicEq; status?: string; saved?: MasterDynamicEq } = {}) {
  mocks.invoke.mockImplementation(async (command: string) => {
    if (command === "stem_models") return { models: [{ id: "htdemucs", status }] };
    return command === "propose_master_dynamic_eq" ? proposal : flashSong();
  });
  const options = { ...defaultMasterOptions, dynamic_eq: saved };
  renderFlash(<MasterDialog onClose={vi.fn()} song={flashSong({
    lyrics: "[Verse]\nText", params: {},
    ...saved && { master: { id: "master", options, status: "cancelled", error: null, finished_at: null, result: null } },
  })} />);
  await screen.findByRole("radio", { name: "Getrennte Spuren" });
}

beforeEach(() => { setLang("de"); mocks.invoke.mockReset(); });
afterEach(cleanup);

it("stays closed, off and out of the job until someone uses it", async () => {
  await open();
  expect(area().open).toBe(false);
  expect(screen.getByText("Aus, solange kein Band gesetzt ist.")).toBeTruthy();
  expect(await sent()).not.toHaveProperty("dynamic_eq");
});

it("fills a proposal in where the listener sees and changes it", async () => {
  await open({ proposal: { vocals: [band] } });
  fireEvent.click(button("Vorschlagen"));
  const group = await screen.findByRole("group", { name: "Gesang · Band 1" });
  expect(calls("propose_master_dynamic_eq")).toEqual([{ id: "song", tracks: true }]);
  expect(screen.getByRole<HTMLInputElement>("radio", { name: "Gesang (1)" }).checked).toBe(true);
  expect(within(group).getByText("3.200 Hz")).toBeTruthy();
  expect(slider("Schwelle zur Lautheit").getAttribute("aria-valuetext")).toBe("-8,5 dB");
  fireEvent.change(slider("Höchste Absenkung"), { target: { value: "2" } });
  expect((await sent()).dynamic_eq).toEqual({ song: [], vocals: [{ ...band, reduction: 2 }], other: [] });
});

it("says when a song needs nothing and keeps the bands set by hand", async () => {
  await open({ saved: { song: [band] } });
  expect(area().open).toBe(true);
  fireEvent.click(button("Vorschlagen"));
  await screen.findByText(/Kein Bereich wird zeitweise zu laut/);
  expect(slider("Frequenz").getAttribute("aria-valuetext")).toBe("3.200 Hz");
});

it("takes up to three bands by hand and turns off with the last one", async () => {
  await open({ status: "missing" });
  expect(screen.queryByRole("group", { name: /Wirkt auf/ })).toBeNull();
  for (let count = 0; count < 3; count++) fireEvent.click(button("Band hinzufügen"));
  expect(button("Band hinzufügen").disabled).toBe(true);
  for (let count = 0; count < 3; count++) fireEvent.click(button("Entfernen · Ganzer Song · Band 1"));
  expect(screen.getByText("Aus, solange kein Band gesetzt ist.")).toBeTruthy();
  expect((await sent()).dynamic_eq).toEqual({ song: [] });
});

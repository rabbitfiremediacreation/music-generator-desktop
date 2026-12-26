// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../../i18n.js";
import type { Staff } from "../../types";
import { flashSong, renderFlash } from "../test-support";
import type { FlashLeadSheet } from "../types";
import { LeadSheetButton } from "./LeadSheetButton";
import { staffPages } from "./pages";
import { leadSheetAbc } from "./staves";

const staff = (height = 100): Staff => ({
  width: 680, height, shapes: [{ path: "M 0 0 L 9 0z", matrix: [1, 0, 0, 1, 0, 0] }],
  texts: [{ line: [{ column: 0, text: "Am" }], x: 40, y: 12, size: 15, centred: true }],
});
const mocks = vi.hoisted(() => ({ invoke: vi.fn(), engrave: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("./staves", async load => ({ ...await load<object>(), engrave: mocks.engrave }));

const sheet: FlashLeadSheet = {
  key: "F#m", tempo: 92, metre: "4/4", clef: "treble-8",
  sections: [{ name: "", lines: ["z8|"] }, { name: "chorus", lines: ["\"D\"D8|", "E8|"] }],
};
let labs: boolean, read: () => Promise<FlashLeadSheet>;

beforeEach(() => {
  setLang("de");
  labs = true;
  read = async () => sheet;
  mocks.engrave.mockReset().mockResolvedValue([staff(), staff(800)]);
  mocks.invoke.mockReset().mockImplementation(async (name: string) => {
    if (name === "get_settings") return { labs_lead_sheet: labs };
    if (name === "flash_lead_sheet") return read();
    return name === "export_file" ? true : null;
  });
});
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

const button = () => screen.queryByRole("button", { name: "Notenblatt" });
async function open() {
  renderFlash(<LeadSheetButton song={flashSong({})} />);
  fireEvent.click(await screen.findByRole("button", { name: "Notenblatt" }));
  await waitFor(() => expect(document.querySelectorAll(".lead-sheet-paper .staff")).toHaveLength(2));
  return within(screen.getByRole("dialog"));
}

it("stays hidden while the Labs switch is off, and for songs without a vocal line", async () => {
  labs = false;
  renderFlash(<LeadSheetButton song={flashSong({})} />);
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("get_settings", undefined));
  expect(button()).toBeNull();
  expect(mocks.invoke).not.toHaveBeenCalledWith("flash_lead_sheet", expect.anything());
  cleanup();
  labs = true;
  read = async () => { throw "flash_lead_sheet_unavailable"; };
  renderFlash(<LeadSheetButton song={flashSong({})} />);
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_lead_sheet", { id: "song" }));
  await Promise.resolve();
  expect(button()).toBeNull();
});

it("writes the sections with the names of the interface", () => {
  expect(leadSheetAbc(sheet, () => "Refrain")).toBe("X:1\nM:4/4\nL:1/8\nK:F#m clef=treble-8\nz8|\nP:[Refrain]\n\"D\"D8|\nE8|");
});

it("says that the recording can differ, and prints and saves the same pages", async () => {
  const print = vi.fn();
  vi.stubGlobal("print", print);
  const dialog = await open();
  expect(dialog.getByText(/Der Gesang in der Aufnahme kann abweichen/)).toBeTruthy();
  fireEvent.click(dialog.getByRole("button", { name: "Drucken" }));
  await waitFor(() => expect(print).toHaveBeenCalledOnce());
  const [first, second] = document.querySelectorAll("body > .printed-pages > section");
  expect(first.querySelector("pre")?.textContent).toContain("Tonart: F#m · Tempo: 92 BPM");
  expect(second.querySelector("pre")).toBeNull();
  expect(second.querySelector("footer")?.textContent).toBe("Music GeneratorNoten aus der KI-Partitur von ACE Music v1 Flash2/2");
  fireEvent.click(dialog.getByRole("button", { name: "Als PDF speichern" }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("export_file", { request: expect.objectContaining({
    kind: "lead_sheet", id: "song", extension: "pdf",
    sheet: expect.objectContaining({ pages: [{ lines: expect.any(Array), staves: [staff()] }, { lines: [], staves: [staff(800)] }] }),
  }) }));
  fireEvent.click(dialog.getByRole("button", { name: "Schließen" }));
  expect(document.querySelector(".printed-pages")).toBeNull();
});

it("shares staves out to pages, with room for the header on the first one", () => {
  const counts = (lines: number) => staffPages(Array.from({ length: 17 }, () => staff(105)), lines).map(page => page.length);
  expect(counts(0)).toEqual([8, 8, 1]);
  expect(counts(3)).toEqual([7, 8, 2]);
  expect(staffPages([staff(2000), staff()], 3).map(page => page.length)).toEqual([1, 1]);
});

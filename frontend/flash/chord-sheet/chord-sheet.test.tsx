// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../../i18n.js";
import { DesktopFrame } from "../../react/desktop";
import { SongDetails } from "../../react/library/SongDetails";
import { flashSong, renderFlash } from "../test-support";
import type { FlashChordSheet } from "../types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), confirm: vi.fn(), close: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: mocks.confirm }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({ onCloseRequested: mocks.close }) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

const sheet: FlashChordSheet = { key: "Am", tempo: 92, metre: "3/4", sections: [{ name: "verse", bars: 2, chords: [{ name: "Am", bar: 0 }, { name: "G", bar: 1 }] }] };
let labs: boolean, read: () => Promise<FlashChordSheet>;

beforeEach(() => {
  setLang("de");
  labs = true;
  read = async () => sheet;
  mocks.confirm.mockReset().mockResolvedValue(false);
  mocks.close.mockReset().mockResolvedValue(() => {});
  mocks.invoke.mockReset().mockImplementation(async (name: string) => {
    if (name === "get_settings") return { labs_chord_sheet: labs };
    if (name === "flash_chord_sheet") return read();
    if (name === "export_file") return true;
    if (name === "queue") return { active: false, queued: 0, running: [] };
    if (name === "flash_sections") return [];
    return null;
  });
});
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

function renderDetails(patch = {}) {
  const song = flashSong({ lyrics: "[Verse]\nGrüße vom Meer", ...patch });
  return renderFlash(<DesktopFrame><SongDetails song={song} pane={null} onPane={() => {}} onReuse={() => {}} onMaster={() => {}} change={() => {}} /></DesktopFrame>);
}
const click = (name: string) => fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name }));
const text = () => screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Akkordblatt" });
async function open() {
  fireEvent.click(await screen.findByRole("button", { name: "Akkordblatt" }));
  return text();
}
const settled = () => waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("get_settings", undefined));

it("stays hidden while the Labs switch is off", async () => {
  labs = false;
  renderDetails();
  await settled();
  expect(screen.queryByRole("button", { name: "Akkordblatt" })).toBeNull();
  expect(mocks.invoke).not.toHaveBeenCalledWith("flash_chord_sheet", expect.anything());
});

it("is not offered without a readable score that has chords", async () => {
  const asked = () => waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_chord_sheet", { id: "song" }));
  for (const answer of [async () => { throw "flash_score_notation:12:(3EFG"; }, async () => ({ ...sheet, sections: [{ name: "verse", bars: 2, chords: [] }] })]) {
    read = answer;
    renderDetails();
    await asked();
    await Promise.resolve();
    expect(screen.queryByRole("button", { name: "Akkordblatt" })).toBeNull();
    cleanup();
    mocks.invoke.mockClear();
  }
  renderDetails({ result_meta: { flash: { score: null } } });
  await Promise.resolve();
  expect(mocks.invoke).not.toHaveBeenCalledWith("flash_chord_sheet", expect.anything());
});

it("opens an editable sheet with a header and says that the positions are approximate", async () => {
  renderDetails();
  expect((await open()).value).toBe("Harbour A\nTonart: Am · Tempo: 92 BPM · Takt: 3/4\n\n[Verse]\nAm     G\nGrüße vom Meer\n");
  expect(screen.getByText(/Positionen der Akkorde sind ungefähr/)).toBeTruthy();
});

it("prints the corrected text above the names of the app and the model", async () => {
  const print = vi.fn();
  vi.stubGlobal("print", print);
  renderDetails();
  fireEvent.change(await open(), { target: { value: "Dm\nMeine Zeile" } });
  click("Drucken");
  await waitFor(() => expect(print).toHaveBeenCalledOnce());
  const page = document.querySelector("body > .printed-pages > section")!;
  expect(page.querySelector("pre")?.textContent).toBe("Dm\nMeine Zeile");
  expect(page.querySelector("footer")?.textContent).toBe("Music GeneratorAkkorde aus der KI-Partitur von ACE Music v1 Flash1/1");
});

it("asks before closing only while corrections are not in a PDF", async () => {
  renderDetails();
  fireEvent.change(await open(), { target: { value: "Dm\nMeine Zeile" } });
  click("Schließen");
  await waitFor(() => expect(mocks.confirm).toHaveBeenCalledOnce());
  expect(text().value).toBe("Dm\nMeine Zeile");
  click("Als PDF speichern");
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("export_file", { request: expect.objectContaining({
    kind: "chord_sheet", id: "song", extension: "pdf", sheet: {
      title: "Harbour A", notice: [{ column: 0, text: "Akkorde aus der KI-Partitur von ACE Music v1 Flash" }],
      pages: [{ lines: [[{ column: 0, text: "Dm" }], [{ column: 0, text: "Meine Zeile" }]] }],
    },
  }) }));
  await new Promise(resolve => setTimeout(resolve));
  click("Schließen");
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(mocks.confirm).toHaveBeenCalledOnce();
  expect(document.querySelector(".printed-pages")).toBeNull();
});

it("keeps corrections unsaved when the save dialog is cancelled, and guards the window as well", async () => {
  const answer = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name: string) => name === "export_file" ? false : answer(name));
  renderDetails();
  fireEvent.change(await open(), { target: { value: "Dm" } });
  click("Als PDF speichern");
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("export_file", expect.anything()));
  mocks.close.mock.calls[0][0]({ preventDefault: () => {} });
  await waitFor(() => expect(mocks.confirm).toHaveBeenCalledWith(expect.stringContaining("Akkordblatt"), expect.anything()));
  expect(mocks.invoke).not.toHaveBeenCalledWith("exit_app", undefined);
  mocks.confirm.mockResolvedValue(true);
  click("Schließen");
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
});

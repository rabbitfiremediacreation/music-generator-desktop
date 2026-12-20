// @vitest-environment happy-dom
import "@testing-library/jest-dom/vitest";
import { confirm } from "@tauri-apps/plugin-dialog";
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import { DEFAULT_PREFERENCES } from "../react/generation/form-state";
import { GenerationForm } from "../react/generation/GenerationForm";
import { LoraFields } from "../react/generation/LoraFields";
import { modelInferenceOptions, restoreModelInference } from "../react/generation/model-inference";
import { SongDetails, type SongPane } from "../react/library/SongDetails";
import { LoraManager } from "../react/models/LoraManager";
import { songErrorKey } from "../song-errors";
import type { LoraAdapter, ModelCatalog } from "../types";
import { FlashRetake } from "./FlashRetake";
import { flashSong, renderFlash } from "./test-support";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: vi.fn(async () => true) }));

const id = "ab12".repeat(16);
const own: LoraAdapter = {
  id, source: { repository: "Meine Stimme", revision: id, directory: "", local: true },
  license: null, base: "ace-music-flash", base_revision: null, bytes: 3 * 1024 ** 2, verified: true,
};
const other: LoraAdapter = { ...own, id: "other", base: "YuE2-3B", source: { repository: "owner/yue", revision: "c", directory: "" } };
const selection = { provider: "ace-music-flash", synthesis: "ace-music-flash-native-4bit", language: "" };
const catalog = (...loras: LoraAdapter[]) => ({ loras, models: [], expert_mode: false }) as unknown as ModelCatalog;

let failure: string | undefined;
beforeEach(() => {
  setLang("de");
  failure = undefined;
  mocks.invoke.mockReset().mockImplementation(async (name: string) => {
    if (name === "model_catalog") return catalog(own, other);
    if (name === "get_generation_form_preferences") return DEFAULT_PREFERENCES;
    if (name === "generation_policy") return { defaults: DEFAULT_PREFERENCES };
    if (failure) throw failure;
  });
});
afterEach(cleanup);

function manager(...loras: LoraAdapter[]) {
  renderFlash(<LoraManager catalog={catalog(...loras)} selection={selection} disabled={false} />);
  screen.getByText("LoRA", { selector: "summary" }).closest("details")!.open = true;
}
const called = (name: string) => mocks.invoke.mock.calls.filter(call => call[0] === name).map(call => call[1]);

it("takes own files and folders and neither suggests nor searches", async () => {
  manager();
  fireEvent.click(screen.getByRole("button", { name: "Datei wählen" }));
  await waitFor(() => expect(screen.getByRole("button", { name: "Ordner wählen" })).toBeEnabled());
  fireEvent.click(screen.getByRole("button", { name: "Ordner wählen" }));
  await waitFor(() => expect(called("import_flash_lora")).toEqual([
    { title: "Datei wählen", folder: false }, { title: "Ordner wählen", folder: true },
  ]));
  expect(screen.queryByRole("searchbox")).toBeNull();
  expect(screen.queryByRole("link")).toBeNull();
  expect(called("list_lora_suggestions")).toEqual([]);
});

it("explains in words why a file was refused", async () => {
  failure = "flash_lora_other_model";
  manager();
  fireEvent.click(screen.getByRole("button", { name: "Datei wählen" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("passt nicht zum Sprachmodell von ACE Music v1 Flash");
});

it("lists and removes only the LoRAs of Flash", async () => {
  manager(own, other);
  const card = within(screen.getByRole("article", { name: "Meine Stimme" }));
  expect(card.getByText(id.slice(0, 12))).toBeVisible();
  expect(screen.getAllByRole("article")).toHaveLength(1);
  fireEvent.click(card.getByRole("button", { name: "Löschen" }));
  await waitFor(() => expect(called("remove_lora")).toEqual([{ id }]));
});

it("identifies the local copy and respects a cancelled deletion", async () => {
  vi.mocked(confirm).mockResolvedValueOnce(false);
  manager(own);
  const remove = screen.getByRole("button", { name: "Löschen" });
  fireEvent.click(remove);
  await waitFor(() => expect(confirm).toHaveBeenCalledWith(
    expect.stringContaining(`„Meine Stimme“ aus der App löschen? Die Originaldatei bleibt erhalten.\n\nPrüfsumme ${id.slice(0, 12)}`),
    expect.objectContaining({ kind: "warning", cancelLabel: "Abbrechen" })));
  await waitFor(() => expect(remove).toBeEnabled());
  expect(called("remove_lora")).toEqual([]);
});

it("offers the official range of strengths", async () => {
  const change = vi.fn();
  renderFlash(<LoraFields selection={selection} value={{ id, scale: 1 }} onChange={change} />);
  const slider = await screen.findByRole("slider", { name: "LoRA-Stärke" });
  expect(slider).toHaveAttribute("min", "0.05");
  expect(slider).toHaveAttribute("max", "2");
  expect(screen.getAllByRole("option").map(option => option.textContent)).toEqual(["Ohne LoRA", "Meine Stimme"]);
});

it("distinguishes local copies sharing a name by the checksum shown in the manager", async () => {
  const second = "ba43".repeat(16);
  mocks.invoke.mockResolvedValueOnce(catalog(own, { ...own, id: second, source: { ...own.source, revision: second } }));
  renderFlash(<LoraFields selection={selection} onChange={vi.fn()} />);
  expect(await screen.findByRole("option", { name: "Meine Stimme · ab12ab12ab12" })).toHaveValue(id);
  expect(screen.getByRole("option", { name: "Meine Stimme · ba43ba43ba43" })).toHaveValue(second);
});

it("shows creativity just below quality and keeps LoRA and stage settings in Advanced", async () => {
  renderFlash(<GenerationForm selection={selection} settingsBlocked={false} />);
  const creativity = await screen.findByRole("slider", { name: "Kreativität" });
  const quality = screen.getByRole("group", { name: "Qualität" });
  expect(quality.nextElementSibling).toContainElement(creativity);
  const advanced = screen.getByText("Erweitert").closest("details")!;
  expect(advanced.open).toBe(false);
  expect(advanced).not.toContainElement(creativity);
  fireEvent.click(screen.getByText("Erweitert"));
  const lora = await within(advanced).findByRole("combobox", { name: "LoRA" });
  fireEvent.change(lora, { target: { value: id } });
  expect(within(advanced).getByRole("slider", { name: "LoRA-Stärke" })).toBeVisible();
  expect(within(advanced).getByText("Kreativität pro Stufe")).toBeVisible();
});

it("blocks the generation shortcut while managing Flash LoRAs", async () => {
  setLang("en");
  renderFlash(<GenerationForm selection={selection} settingsBlocked={false} />);
  fireEvent.click(await screen.findByText("Advanced"));
  const manage = await screen.findByRole("button", { name: "Manage" });
  const submit = vi.spyOn(manage.closest("form")!, "requestSubmit").mockImplementation(() => {});
  const generate = () => fireEvent.keyDown(document, { altKey: true, code: "KeyG" });
  fireEvent.click(manage);
  const dialog = within(await screen.findByRole("dialog", { name: "Manage Flash LoRAs" }));
  generate();
  expect(submit).not.toHaveBeenCalled();
  fireEvent.click(dialog.getByRole("button", { name: "Close" }));
  generate();
  expect(submit).toHaveBeenCalledOnce();
});

it("sends a chosen LoRA and nothing for songs without one", () => {
  const lora = { id, scale: 0.7 };
  expect(restoreModelInference({ lora }, selection).lora).toEqual(lora);
  expect(modelInferenceOptions(selection, { lora })).toEqual({ lora });
  expect(modelInferenceOptions(selection, {})).toEqual({});
});

it("keeps the name and strength visible and shows the full checksum only in recording details", () => {
  const song = flashSong();
  song.params = { ...song.params, lora: { id, scale: 0.7 }, lora_adapter: own };
  const details = (pane: SongPane) => <SongDetails song={song} pane={pane} onPane={vi.fn()} onReuse={vi.fn()} onMaster={vi.fn()} change={vi.fn()} />;
  const { container, update } = renderFlash(details(null));
  expect(container).toHaveTextContent("LoRA · Meine Stimme · Stärke 0,7");
  expect(container).not.toHaveTextContent("Prüfsumme");
  expect(container).not.toHaveTextContent(id.slice(0, 12));
  update(details("info"));
  expect(screen.getByText(id)).toBeVisible();
  update(details("score"));
  expect(screen.queryByText(id)).toBeNull();
});

it("lets users manage the first local adapter without selecting it or offering downloads", async () => {
  let installed = false;
  mocks.invoke.mockImplementation(async (name: string) => {
    if (name === "model_catalog") return installed ? catalog(own) : catalog(other);
    if (name === "import_flash_lora") { installed = true; return id; }
  });
  const change = vi.fn();
  renderFlash(<LoraFields selection={selection} onChange={change} />);
  const select = screen.getByRole("combobox", { name: "LoRA" });
  expect(select).toBeDisabled();
  fireEvent.click(screen.getByRole("button", { name: "Verwalten" }));
  const dialog = within(await screen.findByRole("dialog", { name: "Flash-LoRAs verwalten" }));
  expect(await dialog.findByText(/noch keine Flash-LoRA/)).toBeVisible();
  expect(dialog.getByText(/Exhibit A/)).toBeVisible();
  expect(dialog.queryByRole("searchbox")).toBeNull();
  expect(dialog.queryByRole("link")).toBeNull();
  fireEvent.click(dialog.getByRole("button", { name: "Datei wählen" }));
  expect(await dialog.findByRole("article", { name: "Meine Stimme" })).toBeVisible();
  fireEvent.click(dialog.getByRole("button", { name: "Schließen" }));
  expect(select).toBeEnabled();
  expect(select).toHaveValue("");
  expect(change).not.toHaveBeenCalled();
  expect(called("list_lora_suggestions")).toEqual([]);
});

it("offers a retry instead of an empty list when the local catalog failed to load", async () => {
  mocks.invoke.mockRejectedValueOnce(new Error("Catalog unavailable"));
  renderFlash(<LoraFields selection={selection} onChange={vi.fn()} />);
  fireEvent.click(screen.getByRole("button", { name: "Verwalten" }));
  const error = await screen.findByRole("alert");
  expect(error).toHaveTextContent("Catalog unavailable");
  expect(screen.queryByText(/noch keine Flash-LoRA/)).toBeNull();
  fireEvent.click(within(error).getByRole("button"));
  expect(await screen.findByRole("article", { name: "Meine Stimme" })).toBeVisible();
});

it("takes the LoRA along to a new ending and says when it is missing", async () => {
  failure = "lora_missing";
  const song = flashSong();
  song.params = { ...song.params, lora: { id, scale: 0.7 } };
  renderFlash(<FlashRetake song={song} duration={60} />);
  fireEvent.change(screen.getByRole("spinbutton"), { target: { value: "20" } });
  fireEvent.click(screen.getByRole("button", { name: "Neues Ende erzeugen" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("Die gespeicherte Adapterrevision fehlt oder ist beschädigt.");
  expect(called("generate")[0].request.lora).toEqual({ id, scale: 0.7 });
  expect(songErrorKey("lora_missing")).toBe("lora_missing");
});

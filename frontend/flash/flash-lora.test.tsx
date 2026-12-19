// @vitest-environment happy-dom
import "@testing-library/jest-dom/vitest";
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import { LoraFields } from "../react/generation/LoraFields";
import { modelInferenceOptions, restoreModelInference } from "../react/generation/model-inference";
import { LoraManager } from "../react/models/LoraManager";
import { songErrorKey } from "../song-errors";
import type { LoraAdapter, ModelCatalog } from "../types";
import { FlashRetake } from "./FlashRetake";
import { FlashSongLora } from "./FlashSongLora";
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

it("offers the official range of strengths", async () => {
  const change = vi.fn();
  renderFlash(<LoraFields selection={selection} value={{ id, scale: 1 }} onChange={change} />);
  const slider = await screen.findByRole("slider", { name: "LoRA-Stärke" });
  expect(slider).toHaveAttribute("min", "0.05");
  expect(slider).toHaveAttribute("max", "2");
  expect(screen.getAllByRole("option").map(option => option.textContent)).toEqual(["Ohne LoRA", "Meine Stimme · LM · ab12ab1"]);
});

it("sends a chosen LoRA and nothing for songs without one", () => {
  const lora = { id, scale: 0.7 };
  expect(restoreModelInference({ lora }, selection).lora).toEqual(lora);
  expect(modelInferenceOptions(selection, { lora })).toEqual({ lora });
  expect(modelInferenceOptions(selection, {})).toEqual({});
});

it("names LoRA, strength and checksum of a song", () => {
  const { params } = flashSong();
  const { container, update } = renderFlash(<FlashSongLora params={params} />);
  expect(container).toBeEmptyDOMElement();
  update(<FlashSongLora params={{ ...params, lora: { id, scale: 0.7 }, lora_adapter: own }} />);
  expect(container).toHaveTextContent("LoRA: Meine Stimme · Stärke 0,7 · Prüfsumme ab12ab12ab12");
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

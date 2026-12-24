// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import { SongFacts } from "../react/library/SongFacts";
import { catalogWithFlash, saved } from "../react/models/model-fixtures";
import type { ModelCatalog, Settings } from "../types";
import { FlashEngineSettings } from "./FlashEngineSettings";
import { flashSong, renderFlash } from "./test-support";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const onChange = vi.fn();
const settings: Settings = { ...saved(), flash_dit_precision: "8-bit", flash_low_vram: false };
function show(catalog: ModelCatalog) {
  mocks.invoke.mockImplementation(async (name: string) => name === "model_catalog" ? catalog : undefined);
  return renderFlash(<FlashEngineSettings settings={settings} onChange={onChange} />);
}
beforeEach(() => { setLang("de"); mocks.invoke.mockReset(); onChange.mockReset(); });
afterEach(cleanup);

it("offers what the catalog lists in a closed section and explains the consequences", async () => {
  show(catalogWithFlash(null));
  const section = (await screen.findByText("ACE Music v1 Flash · Native MLX")).closest("details")!;
  expect(section.open).toBe(false);
  const precision = within(section).getByLabelText<HTMLSelectElement>("DiT precision");
  expect([...precision.options].map(option => option.value)).toEqual(["BF16", "8-bit", "4-bit"]);
  expect(precision.value).toBe("8-bit");
  expect(section.textContent).toContain("Auch bei gleichem Seed kann ein anderer Song entstehen.");
  expect(section.textContent).toContain("Jeder Song lädt die Modelle neu");
  fireEvent.change(precision, { target: { value: "4-bit" } });
  expect(onChange).toHaveBeenLastCalledWith({ flash_dit_precision: "4-bit" });
  fireEvent.click(within(section).getByLabelText("Low VRAM"));
  expect(onChange).toHaveBeenLastCalledWith({ flash_low_vram: true });
});

it("keeps Low VRAM on where memory is short", async () => {
  const catalog = catalogWithFlash(null);
  catalog.hardware.ram_bytes = 16 * 1024 ** 3;
  show(catalog);
  const lowVram = await screen.findByLabelText<HTMLInputElement>("Low VRAM");
  expect([lowVram.checked, lowVram.disabled]).toEqual([true, true]);
  expect(screen.getByText(/Auf diesem Computer immer an/)).toBeTruthy();
});

it("follows the abilities of the engine", async () => {
  const catalog = catalogWithFlash(null);
  catalog.profiles = catalog.profiles!.map(profile => ({ ...profile, engine_settings: profile.engine_settings && { dit_precision: ["BF16"], low_vram: false, low_vram_below_ram_bytes: 0 } }));
  show(catalog);
  const precision = await screen.findByLabelText<HTMLSelectElement>("DiT precision");
  expect(precision.options).toHaveLength(1);
  expect(screen.queryByLabelText("Low VRAM")).toBeNull();
});

it("stays away while no engine with such settings is installed", async () => {
  const { client } = show(catalogWithFlash());
  await vi.waitFor(() => expect(client.getQueryData(["models", "catalog"])).toBeTruthy());
  expect(screen.queryByText("DiT precision")).toBeNull();
});

it("names both in the recording details only for songs that recorded them", () => {
  const song = flashSong();
  const view = renderFlash(<SongFacts song={song} />);
  expect(view.container.textContent).not.toMatch(/DiT precision|Low VRAM/);
  view.update(<SongFacts song={{ ...song, result_meta: { flash: { dit_precision: "BF16", low_vram: false } } }} />);
  expect(screen.getByText("DiT precision BF16")).toBeTruthy();
  expect(screen.queryByText("Low VRAM")).toBeNull();
  view.update(<SongFacts song={{ ...song, result_meta: { flash: { dit_precision: "4-bit", low_vram: true } } }} />);
  expect(screen.getByText("DiT precision 4-bit")).toBeTruthy();
  expect(screen.getByText("Low VRAM")).toBeTruthy();
});

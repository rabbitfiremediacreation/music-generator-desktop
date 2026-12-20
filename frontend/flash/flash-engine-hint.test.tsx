// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang, t } from "../i18n.js";
import { queryKeys } from "../react/data";
import { SongRow } from "../react/library/SongRow";
import { catalogWithFlash } from "../react/models/model-fixtures";
import type { ModelCatalog } from "../types";
import { flashSong, renderFlash } from "./test-support";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const NATIVE = "ace-music-flash-native-4bit", OFFICIAL = "ace-music-flash-mlx-4bit";
let catalog: ModelCatalog;
const openEngines = vi.fn();
const hint = () => screen.queryByText(t("engine_update_hint"));
const trigger = () => screen.getByRole("button", { name: "In anderer Qualität neu rechnen" });
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command);

/** Report only the engine that runs this model as outdated, or none. */
function outdate(synthesis?: string) {
  catalog.profiles = catalog.profiles!.map(profile => ({
    ...profile, engine_update_available: synthesis !== undefined && (profile.capabilities.flash_service === true) === (synthesis === OFFICIAL),
  }));
}

/** Open the HQ menu of a song made with this model while another model is chosen. */
async function openMenu(synthesis: string) {
  const params = { ...flashSong().params, inference_steps: 16, model_selection: { provider: "ace-music-flash", synthesis, language: "" } };
  const chosen = { ...params.model_selection, synthesis: synthesis === NATIVE ? OFFICIAL : NATIVE };
  const { client } = renderFlash(<SongRow song={flashSong({ params })} folders={[]} selection={chosen} armed={false} onArm={() => false} onDisarm={() => {}}
    onReuse={() => {}} onError={() => {}} newGroup={false} exportFormats={["wav"]} onOpenEngines={openEngines} />);
  fireEvent.click(trigger());
  await waitFor(() => expect(client.getQueryState(queryKeys.models)?.status).toBe("success"));
  return client;
}

beforeEach(() => {
  setLang("de"); openEngines.mockReset();
  catalog = catalogWithFlash(null);
  mocks.invoke.mockReset().mockImplementation(async (name: string) => name === "model_catalog" ? structuredClone(catalog) : undefined);
});
afterEach(cleanup);

it("follows the engine of the song while another model is chosen", async () => {
  outdate(NATIVE);
  await openMenu(NATIVE);
  await waitFor(() => expect(hint()).toBeTruthy());
});

it.each([[NATIVE, OFFICIAL], [OFFICIAL, NATIVE]])("stays away from a song of %s while only the engine of %s is outdated", async (synthesis, other) => {
  outdate(other);
  await openMenu(synthesis);
  expect(screen.getAllByRole("menuitem")).toHaveLength(3);
  expect(hint()).toBeNull();
});

it("leads to the engines by keyboard and closes the menu without starting anything", async () => {
  outdate(NATIVE);
  await openMenu(NATIVE);
  const engines = await screen.findByRole("menuitem", { name: t("settings_page_engines"), description: t("engine_update_hint") });
  expect(document.activeElement?.textContent).toContain("Hoch");
  fireEvent.keyDown(document.activeElement!, { key: "ArrowUp" });
  expect(document.activeElement).toBe(engines);
  fireEvent.keyDown(engines, { key: "ArrowDown" });
  expect(document.activeElement?.textContent).toContain("Hoch");
  fireEvent.click(engines);
  expect(openEngines).toHaveBeenCalledOnce();
  expect(screen.queryByRole("menu")).toBeNull();
  expect(document.activeElement).toBe(trigger());
  expect(calls("flash_rerender")).toHaveLength(0);
  expect(calls("install_engine_package")).toHaveLength(0);
});

it("still renders the song again on an outdated engine", async () => {
  outdate(NATIVE);
  await openMenu(NATIVE);
  await waitFor(() => expect(hint()).toBeTruthy());
  fireEvent.click(screen.getByRole("menuitem", { name: /Ultra/ }));
  await waitFor(() => expect(calls("flash_rerender")).toEqual([["flash_rerender", { id: "song", steps: 100 }]]));
  expect(openEngines).not.toHaveBeenCalled();
});

it("disappears from the open menu once the catalog reports the update", async () => {
  outdate(NATIVE);
  const client = await openMenu(NATIVE);
  await waitFor(() => expect(hint()).toBeTruthy());
  outdate();
  await act(() => client.invalidateQueries({ queryKey: queryKeys.models }));
  await waitFor(() => expect(hint()).toBeNull());
  expect(screen.getAllByRole("menuitem")).toHaveLength(3);
});

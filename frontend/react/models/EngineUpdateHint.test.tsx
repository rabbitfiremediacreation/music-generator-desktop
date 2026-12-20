// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { setLang, t } from "../../i18n.js";
import type { EnginePackage, ModelCatalog, ModelSelection } from "../../types";
import { createAppQueryClient } from "../data";
import { I18nProvider } from "../i18n";
import { EnginesSettings } from "../settings/EnginesSettings";
import { standard } from "../setup/fixtures";
import { catalogWithFlash, catalogWithNativeProfiles, saved } from "./model-fixtures";
import { ModelPickerBar } from "./ModelPickerBar";

const ipc = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: ipc.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

let catalog: ModelCatalog, packages: EnginePackage[];
const openEngines = vi.fn();
const hint = () => screen.queryByText(t("engine_update_hint"));
const commands = () => ipc.invoke.mock.calls.map(([name]) => name as string);

beforeEach(() => {
  setLang("de"); openEngines.mockReset();
  catalog = { ...catalogWithNativeProfiles(), ace_step_available: true, ace_step_update_available: false };
  packages = [];
  ipc.invoke.mockReset().mockImplementation(async (name: string) => {
    if (name === "model_catalog") return structuredClone(catalog);
    if (name === "engine_package_status") return packages;
    if (name === "get_settings") return saved();
  });
});
afterEach(cleanup);

/** Report the engine of every profile of this provider in the given state. */
function engineOf(provider: string, engine_installed: boolean, engine_update_available: boolean) {
  catalog.profiles = catalog.profiles!.map(profile => profile.selection.provider === provider
    ? { ...profile, engine_installed, engine_update_available } : profile);
  return catalog.profiles.find(profile => profile.selection.provider === provider)!.selection;
}

function mount(selection: ModelSelection | undefined, withSettings = false) {
  const client = createAppQueryClient();
  const tree = (chosen: ModelSelection | undefined) => <QueryClientProvider client={client}><I18nProvider>
    <ModelPickerBar scope="creator" selection={chosen} options={[]} loading={false} disabled={false} allowed
      onChange={() => {}} onOpenEngines={openEngines} />
    {withSettings && <EnginesSettings onOpenModels={() => {}} />}
  </I18nProvider></QueryClientProvider>;
  const view = render(tree(selection));
  return { client, choose: (next: ModelSelection) => view.rerender(tree(next)) };
}

it("leads from an outdated engine to the engine settings without starting anything", async () => {
  mount(engineOf("heartmula", true, true));
  await waitFor(() => expect(hint()).toBeTruthy());
  fireEvent.click(screen.getByRole("button", { name: t("settings_page_engines") }));
  expect(openEngines).toHaveBeenCalledOnce();
  expect(new Set(commands())).toEqual(new Set(["model_catalog"]));
});

it("covers ACE-Step, which has no profile of its own", async () => {
  catalog.ace_step_update_available = true;
  mount(standard);
  await waitFor(() => expect(hint()).toBeTruthy());
});

it("follows the chosen model", async () => {
  const outdated = engineOf("heartmula", true, true), current = engineOf("yue2", true, false);
  const { choose } = mount(current);
  await waitFor(() => expect(commands()).toContain("model_catalog"));
  expect(hint()).toBeNull();
  choose(outdated);
  await waitFor(() => expect(hint()).toBeTruthy());
  choose(standard);
  expect(hint()).toBeNull();
});

it.each<[string, () => ModelSelection | undefined]>([
  ["the engine is current", () => engineOf("heartmula", true, false)],
  ["the engine is missing", () => engineOf("heartmula", false, false)],
  ["the build reports no engine packages", () => catalog.profiles![0].selection],
  ["no model is chosen", () => { engineOf("heartmula", true, true); return undefined; }],
  ["the publisher's Flash runtime is outdated and its own setup asks for it", () => {
    catalog = catalogWithFlash("engine_install_required");
    return catalog.profiles![0].selection;
  }],
])("stays away when %s", async (_, prepare) => {
  const { client } = mount(prepare());
  await waitFor(() => expect(client.isFetching()).toBe(0));
  expect(hint()).toBeNull();
});

it("stays away when the catalog cannot be read", async () => {
  const selection = engineOf("heartmula", true, true);
  ipc.invoke.mockRejectedValue(new Error("unavailable"));
  const { client } = mount(selection);
  await waitFor(() => expect(client.getQueryState(["models", "catalog"])?.status).toBe("error"));
  expect(hint()).toBeNull();
});

it("disappears after the update without a restart", async () => {
  const selection = engineOf("heartmula", true, true);
  const engine: EnginePackage = { id: "audio-cpp", bytes: 1024, installed: true, update_available: true, removable: true,
    install_command: null, installed_version: null, available_version: null };
  packages = [engine];
  const invoke = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation(async (name: string) => {
    if (name !== "install_engine_package") return invoke(name);
    packages = [{ ...engine, update_available: false }];
    engineOf("heartmula", true, false);
  });
  mount(selection, true);
  await waitFor(() => expect(hint()).toBeTruthy());
  fireEvent.click(await screen.findByRole("button", { name: /^Aktualisieren · audio\.cpp/ }));
  await waitFor(() => expect(hint()).toBeNull());
});

it("drops the hint when the state after an update is unknown", async () => {
  const { client } = mount(engineOf("heartmula", true, true));
  await waitFor(() => expect(hint()).toBeTruthy());
  ipc.invoke.mockRejectedValue(new Error("unavailable"));
  await client.invalidateQueries({ queryKey: ["models", "catalog"] });
  await waitFor(() => expect(hint()).toBeNull());
});

// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it } from "vitest";
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { setLang, t } from "../../i18n.js";
import type { ModelCatalog, Settings } from "../../types";
import { standard } from "../setup/fixtures";
import { catalogWithNativeProfiles } from "./model-fixtures";
import { handlers, ipc, mountControls, openInstalled, resetDesktop, saved, turbo, xl } from "./test-support";

let catalog: ModelCatalog, settings: Settings;
beforeEach(() => {
  resetDesktop(); setLang("de");
  settings = saved();
  catalog = catalogWithNativeProfiles();
  catalog.hardware.ram_bytes = 64 * 1024 ** 3;
  heartmula().available = true;
  const invoke = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "get_settings") return settings;
    return name === "model_catalog" ? structuredClone(catalog) : invoke(name, args);
  });
});
afterEach(cleanup);

const heartmula = () => catalog.profiles![0];
const asset = (file: string) => catalog.models.find(model => model.file === file)!;
/** Put `files` on disk without a valid checksum proof. */
function copied(files: string[]) {
  catalog.models = catalog.models.map(model => files.includes(model.file) ? { ...model, present: true, verified: false } : model);
}
async function ready() { await waitFor(() => expect((screen.getByRole("combobox") as HTMLSelectElement).disabled).toBe(false)); }
const hint = () => screen.queryByText(t("model_verify_hint"));
const openList = () => fireEvent.click(screen.getByRole("button", { name: t("models_installed_title") }));

function refresh() { act(() => handlers.get("models-changed")!({ payload: undefined })); }

it("leads to the installed models and disappears after the check", async () => {
  copied(heartmula().files);
  mountControls(); await ready();
  expect(hint()).toBeTruthy();
  openList();
  expect(openInstalled).toHaveBeenCalledWith("music");
  catalog.models = catalog.models.map(model => ({ ...model, verified: model.present }));
  refresh();
  await waitFor(() => expect(hint()).toBeNull());
  expect(screen.getByRole("option", { name: /HeartMuLa/ })).toBeTruthy();
});

it("follows the waiting files from the music models to the language models", async () => {
  copied([standard.synthesis, standard.language]);
  mountControls(); await screen.findByText(t("model_verify_hint"));
  openList();
  expect(openInstalled).toHaveBeenLastCalledWith("music");
  asset(standard.synthesis).verified = true;
  refresh();
  await waitFor(() => { openList(); expect(openInstalled).toHaveBeenLastCalledWith("text"); });
});

it.each<[string, () => void]>([
  ["nothing waits", () => {}],
  ["only parts of a model are installed", () => copied(heartmula().files.slice(1))],
  ["only the title model waits", () => { catalog.title_model = { ...catalog.title_model, present: true, verified: false }; }],
  ["the engine is missing", () => { copied(heartmula().files); heartmula().available = false; }],
  ["the model needs more memory", () => {
    copied(heartmula().files);
    heartmula().platforms = [{ os: catalog.hardware.platform, arch: "arm64", backend: "metal", minimum_ram_bytes: 128 * 1024 ** 3 }];
  }],
  ["Simple Mode does not offer the model", () => { copied([turbo.synthesis]); settings = { ...settings, expert_mode: false }; }],
  ["an ACE-Step model lacks its companion files", () => {
    copied([xl.synthesis]);
    const dependency = catalog.models.find(model => model.role === "dependency")!;
    dependency.present = dependency.verified = false;
  }],
])("stays away when %s", async (_, prepare) => {
  prepare();
  mountControls();
  await waitFor(() => expect(screen.queryByText(t("desktop_checking"))).toBeNull());
  expect(screen.getByRole("combobox")).toBeTruthy();
  expect(hint()).toBeNull();
});

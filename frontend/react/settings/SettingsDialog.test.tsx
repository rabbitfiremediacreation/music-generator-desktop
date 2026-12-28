// @vitest-environment happy-dom
import { spyOnCanvas2D } from "../../test-canvas";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { openUrl } from "@tauri-apps/plugin-opener";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { I18nProvider } from "../i18n";
import { SettingsDialog } from "./SettingsDialog";
import type { SettingsPage } from "./SettingsNavigation";
import type { EnginePackage, ModelCatalog, Settings } from "../../types";
import { hasObserver } from "../../observer/assets";
import { restoreTheme } from "../../desktop-theme";
import { setLang, t } from "../../i18n.js";
import source from "../../../models/catalog.json";
import { catalogWithFlash } from "../models/model-fixtures";
import { setupFixture, standard } from "../setup/fixtures";
import { rerecordTexts } from "../../rerecord/messages";
import { stemApi, type StemVoices } from "../../stems";

const mocks = vi.hoisted(() => ({ problemReport: vi.fn(), previewModelsFolder: vi.fn(), moveModels: vi.fn(), previewMediaFolder: vi.fn(), moveMedia: vi.fn(), settings: vi.fn(), saveSettings: vi.fn(), checkUpdate: vi.fn(), openSongsFolder: vi.fn(), pickFolder: vi.fn(), mcpSettings: vi.fn(), saveMcpSettings: vi.fn(), phoneAccess: vi.fn(), setPhoneAccess: vi.fn(), modelCatalog: vi.fn(), useModels: vi.fn(), downloadTitleModel: vi.fn(), installCoverArt: vi.fn(), missingCoverCount: vi.fn(), generateMissingCovers: vi.fn(), cancelMissingCovers: vi.fn(), queue: vi.fn(), cancelModelDownload: vi.fn(), generationPolicy: vi.fn(), enginePackages: vi.fn(), installEngine: vi.fn(), removeEngine: vi.fn(), huggingFaceTokenStatus: vi.fn() }));
vi.mock("../../backend", () => ({ backend: mocks }));
vi.mock("../../stems", async importOriginal => {
  const original = await importOriginal<typeof import("../../stems")>();
  return { ...original, stemApi: { ...original.stemApi, models: async () => ({ engine_ready: false, platform_supported: false, models: [] }) } };
});
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));
vi.mock("../../path-dialogs", () => ({ pickFolder: mocks.pickFolder, pathErrorText: (error: unknown) => String(error) }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));

const settings = { ...setupFixture.settings, lm_device: "auto", cpu_iteration_behavior: "ask", timeout_minutes: 60, songs_dir: "/songs", export_format: "wav", expert_mode: false, mp3_available: true, recommended_profiles: [standard] } as Settings;
const catalog = { ...source, expert_mode: false, recommended_profiles: [standard], selection: standard, hardware: { ...setupFixture.hardware, ram_bytes: 64 * 1024 ** 3 }, free_bytes: null, models_dir: "/models", busy: false,
  profiles: [],
  title_model: { ...setupFixture.title_model, verified: true, present: true, partial_bytes: 0 },
  models: source.models.filter(model => model.provider === "ace-step").map(model => ({ ...model, verified: true, present: true, partial_bytes: 0 })),
} as ModelCatalog;
const callbacks = { onClose: vi.fn(), onBusyChange: vi.fn(), onMoveLibrary: vi.fn(), onLayoutChange: vi.fn() };
const modelCallbacks = { onUse: vi.fn(), onManage: vi.fn(), onRecommendedSteps: vi.fn() };
function view(open = true, client = new QueryClient({ defaultOptions: { queries: { retry: false } } }), build = setupFixture.installed_build, platform = "macos") {
  return <QueryClientProvider client={client}><I18nProvider><SettingsDialog open={open} layout="auto" build={build} platform={platform} modelManager={{ selection: standard, currentSelection: standard, selectionRevision: 1, ...modelCallbacks }} {...callbacks} /></I18nProvider></QueryClientProvider>;
}
function goTo(page: SettingsPage) {
  fireEvent.click(screen.getByRole("button", { name: t(`settings_page_${page}`) }));
}

it.each([
  ["models", "One required"], ["llm", "Optional"], ["stems", "Optional"],
] as const)("says what the models on the %s page are for and whether they are needed", async (page, need) => {
  render(view());
  await screen.findByRole("spinbutton");
  goTo(page);
  const heading = screen.getByRole("heading", { name: t(`settings_page_${page}`), level: 3 });
  expect(heading.nextElementSibling?.textContent).toBe(`${need} ${t(`settings_description_${page}`)}`);
});

it("marks no other settings page as needed or optional", async () => {
  render(view());
  await screen.findByRole("spinbutton");
  goTo("library");
  expect(screen.queryByText("Optional")).toBeNull();
  expect(screen.queryByText("One required")).toBeNull();
});

it("opts in to automatic cover art only when generation settings are saved", async () => {
  render(view());
  const toggle = await screen.findByRole<HTMLInputElement>("switch", { name: "Generate cover art" });
  expect(toggle.checked).toBe(false);
  fireEvent.click(toggle);
  expect(mocks.saveSettings).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ generate_cover_art: true }));
});

it("turns on new lyrics in Labs only after showing that the results are experimental", async () => {
  render(view());
  await screen.findByRole("spinbutton");
  goTo("labs");
  const toggle = screen.getByRole<HTMLInputElement>("switch", { name: t("labs_new_lyrics") });
  expect(toggle.checked).toBe(false);
  expect(screen.getByText(/^Experimental: the results do not yet match what we have in mind/)).toBeTruthy();
  fireEvent.click(toggle);
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ labs_new_lyrics: true }));
});

it("offers own voices in Labs only where the engine package supports them", async () => {
  const voices = vi.spyOn(stemApi, "voices");
  voices.mockResolvedValue({ supported: false } as StemVoices);
  render(view());
  await screen.findByRole("spinbutton");
  goTo("labs");
  await waitFor(() => expect(voices).toHaveBeenCalled());
  expect(screen.queryByRole("switch", { name: t("labs_voices") })).toBeNull();
  cleanup();

  voices.mockResolvedValue({ supported: true } as StemVoices);
  render(view());
  await screen.findByRole("spinbutton");
  goTo("labs");
  const toggle = await screen.findByRole<HTMLInputElement>("switch", { name: t("labs_voices") });
  expect(toggle.checked).toBe(false);
  expect(screen.getByText(t("labs_voices_warning"))).toBeTruthy();
  fireEvent.click(toggle);
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ labs_voices: true }));
});

it.each(["labs_chord_sheet", "labs_lead_sheet"])("turns on %s in Labs and says that the recording can differ", async name => {
  render(view());
  await screen.findByRole("spinbutton");
  goTo("labs");
  const toggle = screen.getByRole<HTMLInputElement>("switch", { name: t(name) });
  expect(toggle.checked).toBe(false);
  expect(screen.getByText(t(`${name}_warning`))).toBeTruthy();
  fireEvent.click(toggle);
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ [name]: true }));
});

it("turns on LoRA training in Labs on macOS and says what is untested", async () => {
  render(view());
  await screen.findByRole("spinbutton");
  goTo("labs");
  const toggle = screen.getByRole<HTMLInputElement>("switch", { name: t("labs_training") });
  expect(toggle.checked).toBe(false);
  expect(screen.getByText(/Vocals and whole songs are untested/)).toBeTruthy();
  fireEvent.click(toggle);
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ labs_training: true }));
});

it.each(["macos", "windows"])("turns on VST 3 effects in Labs on %s", async platform => {
  render(view(true, undefined, undefined, platform));
  await screen.findByRole("spinbutton");
  goTo("labs");
  const toggle = screen.getByRole<HTMLInputElement>("switch", { name: t("labs_vst3") });
  expect(toggle.checked).toBe(false);
  expect(screen.getByText(t("labs_vst3_warning"))).toBeTruthy();
  fireEvent.click(toggle);
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ labs_vst3: true }));
});

it("turns on the debug tools for MCP in Labs after naming what agents can read", async () => {
  render(view());
  await screen.findByRole("spinbutton");
  goTo("labs");
  const toggle = screen.getByRole<HTMLInputElement>("switch", { name: t("labs_debug_tools") });
  expect(toggle.checked).toBe(false);
  expect(screen.getByText(/may contain lyrics, titles and file names/)).toBeTruthy();
  fireEvent.click(toggle);
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ labs_debug_tools: true }));
});

it("offers the problem report even if the settings cannot be loaded", async () => {
  mocks.settings.mockRejectedValue(new Error("broken"));
  render(view());
  await screen.findByText(t("settings_load_failed"));
  goTo("report");
  expect(await screen.findByText(/Test report/)).toBeTruthy();
  expect(screen.getByRole<HTMLButtonElement>("button", { name: t("report_copy") }).matches(":disabled")).toBe(false);
});

it.each(["macos", "windows", "linux"])("turns on longer and shorter sound effects in Labs on %s", async platform => {
  render(view(true, undefined, undefined, platform));
  await screen.findByRole("spinbutton");
  goTo("labs");
  const toggle = screen.getByRole<HTMLInputElement>("switch", { name: t("labs_sound_effects") });
  expect(toggle.checked).toBe(false);
  expect(screen.getByText(t("labs_sound_effects_warning"))).toBeTruthy();
  fireEvent.click(toggle);
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ labs_sound_effects: true }));
});

it.each(["macos", "windows", "linux"])("turns on new recordings of a score in Labs on %s", async platform => {
  render(view(true, undefined, undefined, platform));
  await screen.findByRole("spinbutton");
  goTo("labs");
  const toggle = screen.getByRole<HTMLInputElement>("switch", { name: rerecordTexts.en.labs });
  expect(toggle.checked).toBe(false);
  expect(screen.getByText(rerecordTexts.en.labs_warning)).toBeTruthy();
  fireEvent.click(toggle);
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ labs_rerecord: true }));
});

it.each(["windows", "linux"])("turns on support for older graphics cards in Labs on %s", async platform => {
  render(view(true, undefined, undefined, platform));
  await screen.findByRole("spinbutton");
  goTo("labs");
  expect(screen.queryByRole("switch", { name: t("labs_training") })).toBeNull();
  expect(!!screen.queryByRole("switch", { name: t("labs_vst3") })).toBe(platform === "windows");
  const toggle = screen.getByRole<HTMLInputElement>("switch", { name: t("labs_older_gpus") });
  expect(toggle.checked).toBe(false);
  fireEvent.click(toggle);
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ labs_older_gpus: true }));
});

it("leaves support for older graphics cards out of Labs on macOS", async () => {
  render(view());
  await screen.findByRole("spinbutton");
  goTo("labs");
  expect(screen.queryByRole("switch", { name: t("labs_older_gpus") })).toBeNull();
});

it("saves the settings of the Flash engine with the other changes and not before", async () => {
  mocks.settings.mockResolvedValue({ ...settings, flash_dit_precision: "BF16", flash_low_vram: false });
  mocks.modelCatalog.mockResolvedValue(catalogWithFlash(null));
  mocks.enginePackages.mockResolvedValue([]);
  render(view());
  await screen.findByRole("spinbutton");
  goTo("engines");
  fireEvent.change(await screen.findByLabelText("DiT precision"), { target: { value: "8-bit" } });
  fireEvent.click(screen.getByLabelText("Low VRAM"));
  expect(mocks.saveSettings).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ flash_dit_precision: "8-bit", flash_low_vram: true }));
});

it("installs the fixed cover model from model settings without opting into automatic covers", async () => {
  let installed = false;
  mocks.settings.mockImplementation(async () => ({ ...settings, cover_art_supported: true, cover_art_installed: installed }));
  mocks.installCoverArt.mockImplementation(async () => { installed = true; });
  render(view());
  await screen.findByRole("spinbutton");
  goTo("llm");
  expect(screen.getByText("SDXS-512 DreamShaper")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Install cover model" }));
  await screen.findByText("Cover model installed");
  expect(mocks.installCoverArt).toHaveBeenCalledOnce();
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it("fills missing covers from Settings and keeps progress when returning to the page", async () => {
  mocks.settings.mockResolvedValue({ ...settings, cover_art_supported: true, cover_art_installed: true, generate_cover_art: false });
  mocks.missingCoverCount.mockResolvedValue(503);
  let finish!: () => void;
  mocks.generateMissingCovers.mockImplementation(async report => {
    report({ processed: 51, total: 503, failed: 0, last_failure: null });
    await new Promise<void>(resolve => { finish = resolve; });
    return { processed: 503, total: 503, failed: 0, last_failure: null };
  });
  render(view());
  goTo("llm");
  fireEvent.click(await screen.findByRole("button", { name: "Generate missing covers (503)" }));
  goTo("generation");
  goTo("llm");
  expect(await screen.findByText("51 of 503 processed")).toBeTruthy();
  expect(mocks.generateMissingCovers).toHaveBeenCalledOnce();
  mocks.missingCoverCount.mockResolvedValue(0);
  act(finish);
  await screen.findByText("All available tracks have cover art.");
  expect(screen.queryByRole("button", { name: /Generate missing covers/ })).toBeNull();
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it("places connection and expert switches after their labels in the shared row", async () => {
  render(view());
  await screen.findByRole("spinbutton");
  for (const [page, label] of [["mcp", "mcp_enable"], ["phone", "remote"], ["general", "expert_mode"]] as const) {
    goTo(page);
    const control = await screen.findByRole("switch", { name: t(label) });
    const row = control.closest("label.ui-switch-row");
    expect(row?.firstElementChild?.textContent).toBe(t(label));
    expect(row?.lastElementChild).toBe(control);
  }
});

it("downloads, updates and removes engines from Settings, refreshing model choices after each action", async () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const invalidate = vi.spyOn(client, "invalidateQueries");
  const ace: EnginePackage = {
    id: "ace-step", bytes: 1024 ** 2, installed: false, update_available: false, removable: false,
    install_command: null, installed_version: null, available_version: null,
  };
  const bundled = { ...ace, id: "text2midi", bytes: 0, installed: true };
  let packages = [ace, bundled];
  mocks.enginePackages.mockImplementation(async () => packages);
  mocks.installEngine.mockImplementation(async () => { packages = [{ ...ace, installed: true, removable: true }, bundled]; });
  let finishRemoval!: () => void;
  mocks.removeEngine.mockImplementation(() => new Promise<void>(resolve => {
    finishRemoval = () => { packages = [ace, bundled]; resolve(); };
  }));
  render(view(true, client));
  await screen.findByRole("spinbutton");
  goTo("engines");
  expect(await screen.findByRole("button", { name: t("engine_import") })).toBeTruthy();
  const table = within(await screen.findByRole("table", { name: t("settings_page_engines") }));
  expect(table.getByRole("columnheader", { name: t("version") })).toBeTruthy();
  expect(table.getByRole("columnheader", { name: t("browser_size") })).toBeTruthy();
  expect(table.getByRole("cell", { name: "1 MiB" })).toBeTruthy();
  const installName = { name: "Install · acestep.cpp · ACE-Step" };
  const install = table.getByRole("button", installName);
  expect(install.textContent).toBe("Install");
  expect(install.classList.contains("engine-action--install")).toBe(true);
  fireEvent.click(install);
  const removeName = { name: "Remove · acestep.cpp · ACE-Step" };
  const remove = await screen.findByRole("button", removeName);
  expect(remove.textContent).toBe("Remove");
  expect(remove.classList.contains("engine-action--remove")).toBe(true);
  expect(mocks.installEngine).toHaveBeenLastCalledWith({ id: "ace-step" });
  const midiRow = within(table.getByRole("row", { name: /PyTorch Text2midi/ }));
  expect(midiRow.getByText("PyTorch")).toBeTruthy();
  expect(midiRow.queryByRole("button")).toBeNull();

  packages = [{ ...ace, installed: true, update_available: true, removable: true }, bundled];
  fireEvent.click(screen.getByRole("button", { name: t("engine_refresh") }));
  const updateName = { name: "Update · acestep.cpp · ACE-Step" };
  const update = await table.findByRole("button", updateName);
  expect(update.textContent).toBe("Update");
  expect(update.classList.contains("engine-action--update")).toBe(true);
  fireEvent.click(update);
  await waitFor(() => expect(table.queryByRole("button", updateName)).toBeNull());
  expect(mocks.installEngine).toHaveBeenCalledTimes(2);
  expect(mocks.installEngine).toHaveBeenLastCalledWith({ id: "ace-step" });

  fireEvent.click(await waitFor(() => {
    const button = screen.getByRole<HTMLButtonElement>("button", removeName);
    expect(button.disabled).toBe(false);
    return button;
  }));
  await screen.findByText(t("engine_removing"));
  expect(mocks.removeEngine).toHaveBeenCalledWith("ace-step");
  expect(screen.queryByRole("progressbar")).toBeNull();
  await act(async () => finishRemoval());
  await table.findByRole("button", installName);
  expect(screen.queryByRole("button", removeName)).toBeNull();
  expect(invalidate.mock.calls.filter(([filters]) => filters?.queryKey?.[0] === "models")).toHaveLength(4);
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it("distinguishes installed versions and available updates", async () => {
  const latest = "61c7838baf1f7f34769b5b7bd369c0d78edf9535:macos-plugin-v1";
  mocks.enginePackages.mockResolvedValue([
    { id: "audio-cpp", bytes: 1024 ** 2, installed: false, update_available: true, removable: true,
      installed_version: { tag: null, revision: "previous-revision" },
      available_version: { tag: "v0.9.5", revision: latest } },
  ]);
  render(view());
  await screen.findByRole("spinbutton");
  goTo("engines");
  expect((await screen.findByText("Installed version")).parentElement?.textContent).toContain("previous-revision");
  expect(screen.getByText("Available version").parentElement?.textContent).toContain("v0.9.5");
  expect(screen.getByTitle(latest).textContent).toBe("v0.9.5 · 61c7838baf1f");
});
beforeEach(() => {
  mocks.missingCoverCount.mockResolvedValue(0);
  mocks.queue.mockResolvedValue({ active: false });
  mocks.problemReport.mockResolvedValue("Test report");
  vi.clearAllMocks(); setLang("en"); mocks.settings.mockResolvedValue(settings);
  mocks.phoneAccess.mockResolvedValue({ enabled: false, port: 8767, token: "", addresses: [] });
  mocks.mcpSettings.mockResolvedValue({ enabled: false, port: 0, scope: "local", urls: [], running: false, url: null, config_path: "/data/mcp.json", client_config: "{}", managed_by_environment: false, error: null });
  mocks.saveSettings.mockImplementation(async (values: object) => ({ ...settings, ...values }));
  mocks.modelCatalog.mockResolvedValue(structuredClone(catalog));
  mocks.useModels.mockImplementation(async selection => selection);
  mocks.downloadTitleModel.mockResolvedValue(undefined);
  mocks.generationPolicy.mockResolvedValue({ recommended_steps: 30 });
  mocks.enginePackages.mockResolvedValue([]);
  mocks.huggingFaceTokenStatus.mockResolvedValue(false);
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { this.open = false; };
});

it("opens immediately during loading and offers retry after a failed read", async () => {
  mocks.settings.mockRejectedValueOnce(new Error("unavailable"));
  render(view());
  expect(screen.getByRole("dialog")).toBeTruthy();
  const retry = await screen.findByRole("button", { name: t("settings_retry") });
  expect((screen.getByRole("button", { name: t("save") }) as HTMLButtonElement).disabled).toBe(true);
  fireEvent.click(retry);
  await screen.findByRole("spinbutton");
  expect(mocks.settings).toHaveBeenCalledTimes(2);
});

it.each([["de", "Musikerzeugung"], ["en", "Music generation"]])("opens the music model page in %s without saving the settings draft", async (language, label) => {
  setLang(language);
  render(view());
  fireEvent.change(await screen.findByRole("spinbutton"), { target: { value: "75" } });
  const buttons = screen.getAllByRole("button", { name: label });
  expect(buttons).toHaveLength(1);
  expect(screen.queryByRole("button", { name: t("desktop_manage") })).toBeNull();
  fireEvent.click(buttons[0]);
  expect(screen.getByRole("heading", { name: label })).toBeTruthy();
  expect(screen.queryByRole("combobox", { name: t("lm_dev") })).toBeNull();
  expect(screen.queryByRole("switch", { name: t("expert_mode") })).toBeNull();
  expect(screen.queryByRole("spinbutton")).toBeNull();
  expect(callbacks.onClose).not.toHaveBeenCalled();
  expect(await screen.findByRole("table", { name: t("models_music") })).toBeTruthy();
  expect(screen.queryByRole("searchbox")).toBeNull();
  expect(screen.queryByRole("button", { name: t("picker_choose") })).toBeNull();
  expect(screen.getAllByRole("dialog")).toHaveLength(1);
  fireEvent.click(screen.getByRole("button", { name: t("models_add") }));
  const catalogDialog = await screen.findByRole("dialog", { name: t("models_add") });
  fireEvent.click(await within(catalogDialog).findByRole("button", { name: t("picker_use") }));
  await waitFor(() => expect(modelCallbacks.onUse).toHaveBeenCalledWith(standard, 1));
  expect(callbacks.onClose).not.toHaveBeenCalled();
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it("keeps generation busy until a cancelled dialog's device write has finished", async () => {
  let finish!: (settings: Settings) => void;
  mocks.saveSettings.mockImplementationOnce(() => new Promise<Settings>(resolve => { finish = resolve; }));
  const mounted = render(view());
  goTo("llm");
  fireEvent.change(await screen.findByRole("combobox", { name: /Language model/i }), { target: { value: "cpu" } });
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledTimes(1));
  fireEvent.click(screen.getByRole("button", { name: t("cancel") }));
  mounted.rerender(view(false));
  expect(callbacks.onBusyChange).toHaveBeenLastCalledWith(true);
  await act(async () => finish({ ...settings, lm_device: "cpu" }));
  await waitFor(() => expect(callbacks.onBusyChange).toHaveBeenLastCalledWith(false));
});

it("restores the confirmed device after failure and allows switching back to automatic", async () => {
  render(view());
  goTo("llm");
  const device = await screen.findByRole("combobox", { name: /Language model/i });
  mocks.saveSettings.mockRejectedValueOnce(new Error("busy"));
  fireEvent.change(device, { target: { value: "cpu" } });
  await screen.findByText(t("settings_device_failed"));
  expect((device as HTMLSelectElement).value).toBe("auto");
  fireEvent.change(device, { target: { value: "cpu" } });
  await screen.findByText(t("settings_device_saved"));
  await waitFor(() => expect((device as HTMLSelectElement).disabled).toBe(false));
  fireEvent.change(device, { target: { value: "auto" } });
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenLastCalledWith({ lm_device: "auto" }));
});

it("waits for an accepted device write before loading a reopened dialog", async () => {
  let finish!: (settings: Settings) => void;
  mocks.saveSettings.mockImplementationOnce(() => new Promise<Settings>(resolve => { finish = resolve; }));
  const mounted = render(view());
  goTo("llm");
  fireEvent.change(await screen.findByRole("combobox", { name: /Language model/i }), { target: { value: "cpu" } });
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledTimes(1));
  mounted.rerender(view(false)); mounted.rerender(view());
  goTo("llm");
  expect(screen.queryByRole("combobox", { name: /Language model/i })).toBeNull();
  mocks.settings.mockResolvedValue({ ...settings, lm_device: "cpu" });
  await act(async () => finish({ ...settings, lm_device: "cpu" }));
  const device = await screen.findByRole("combobox", { name: /Language model/i });
  expect((device as HTMLSelectElement).value).toBe("cpu");
});

it("retains failed draft edits, blocks duplicate submissions and supports an explicit retry", async () => {
  let reject!: (error: Error) => void;
  mocks.saveSettings.mockImplementationOnce(() => new Promise<Settings>((_, fail) => { reject = fail; }));
  render(view());
  const timeout = await screen.findByRole("spinbutton");
  fireEvent.change(timeout, { target: { value: "75" } });
  const form = screen.getByRole("button", { name: t("save") }).closest("form")!;
  fireEvent.submit(form); fireEvent.submit(form);
  const cancel = new Event("cancel", { cancelable: true }); screen.getByRole("dialog").dispatchEvent(cancel);
  expect(cancel.defaultPrevented).toBe(true);
  expect(callbacks.onClose).not.toHaveBeenCalled();
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledTimes(1));
  await act(async () => reject(new Error("Disk full")));
  await screen.findByRole("alert");
  expect((timeout as HTMLInputElement).value).toBe("75");
  expect(callbacks.onClose).not.toHaveBeenCalled();
  fireEvent.submit(form);
  await waitFor(() => expect(callbacks.onClose).toHaveBeenCalledTimes(1));
  expect(mocks.saveSettings).toHaveBeenLastCalledWith({ timeout_minutes: 75 });
});

it("changes language immediately in Appearance and preserves other settings drafts", async () => {
  mocks.settings.mockResolvedValue({ ...settings, cpu_iteration_behavior: "continue" });
  render(view());
  const behavior = await screen.findByRole("combobox", { name: t("cpu_behavior_label") });
  expect((behavior as HTMLSelectElement).value).toBe("continue");
  fireEvent.change(behavior, { target: { value: "limit_30" } });
  goTo("appearance");
  const language = screen.getByRole<HTMLSelectElement>("combobox", { name: "Language" });
  expect(language.value).toBe("en");
  fireEvent.change(language, { target: { value: "de" } });
  expect(screen.getByRole("heading", { name: "Einstellungen" })).toBeTruthy();
  expect(screen.getByRole("combobox", { name: "Sprache" })).toBe(language);
  expect(localStorage.getItem("ui_lang")).toBe("de");
  expect(mocks.saveSettings).not.toHaveBeenCalled();
  goTo("generation");
  expect((screen.getByRole("combobox", { name: t("cpu_behavior_label") }) as HTMLSelectElement).value).toBe("limit_30");
  fireEvent.submit(screen.getByRole("button", { name: t("save") }).closest("form")!);
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ cpu_iteration_behavior: "limit_30" }));
});

it("discards a native folder reply belonging to a previously closed dialog", async () => {
  let chosen!: (path: string) => void;
  mocks.pickFolder.mockImplementationOnce(() => new Promise<string>(resolve => { chosen = resolve; }));
  const mounted = render(view());
  goTo("library");
  await screen.findByDisplayValue("/songs");
  fireEvent.click(screen.getByRole("button", { name: t("desktop_browse") }));
  mounted.rerender(view(false)); mounted.rerender(view());
  goTo("library");
  const folder = await screen.findByDisplayValue("/songs");
  await act(async () => chosen("/old-dialog-choice"));
  expect((folder as HTMLInputElement).value).toBe("/songs");
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  localStorage.removeItem("desktop_theme");
  localStorage.removeItem("desktop_theme_image");
  localStorage.removeItem("desktop_theme_image_balance");
  restoreTheme();
  delete document.documentElement.dataset.theme;
});

it("saves the device immediately while leaving other edits for explicit save", async () => {
  render(view());
  fireEvent.change(await screen.findByRole("spinbutton"), { target: { value: "75" } });
  goTo("llm");
  const device = await screen.findByRole("combobox", { name: /Sprachmodell|Language model/i });
  fireEvent.change(device, { target: { value: "cpu" } });
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ lm_device: "cpu" }));
  expect(mocks.saveSettings).toHaveBeenCalledTimes(1);
  await waitFor(() => expect((device as HTMLSelectElement).disabled).toBe(false));
  fireEvent.submit(screen.getByRole("button", { name: /^Speichern$|^Save$/i }).closest("form")!);
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenLastCalledWith({ timeout_minutes: 75 }));
  await waitFor(() => expect(callbacks.onClose).toHaveBeenCalledTimes(1));
});

it("switches only the model folder from library settings without moving models", async () => {
  render(view());
  goTo("library");
  const folder = await screen.findByRole("textbox", { name: new RegExp(`^${t("desktop_models_folder")}`) });
  expect((folder as HTMLInputElement).value).toBe("/models");
  expect(screen.getByText(t("settings_models_folder_hint"))).toBeTruthy();
  fireEvent.change(folder, { target: { value: " /Volumes/External/Models " } });
  fireEvent.submit(screen.getByRole("button", { name: t("save") }).closest("form")!);
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ models_dir: "/Volumes/External/Models" }));
  expect(mocks.saveSettings).toHaveBeenCalledOnce();
});

it("chooses the model folder with the native folder dialog", async () => {
  mocks.pickFolder.mockResolvedValueOnce("/picked/models");
  render(view());
  goTo("library");
  await screen.findByDisplayValue("/models");
  fireEvent.click(screen.getByRole("button", { name: `${t("desktop_browse")} ${t("desktop_models_folder")}` }));
  await screen.findByDisplayValue("/picked/models");
  expect(mocks.pickFolder).toHaveBeenCalledWith("models", "/models", true);
  fireEvent.submit(screen.getByRole("button", { name: t("save") }).closest("form")!);
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ models_dir: "/picked/models" }));
});

it("moves the models from library settings and keeps the moved folder in the draft", async () => {
  mocks.pickFolder.mockResolvedValueOnce("/Volumes/External/Models");
  mocks.previewModelsFolder.mockResolvedValueOnce({ files: 2, bytes: 3 * 1024 ** 3, existing: 0, copy_required: false, free_bytes: null, can_move: true });
  mocks.moveModels.mockImplementationOnce(async (folder: string) => ({ ...settings, models_dir: folder }));
  render(view());
  goTo("library");
  await screen.findByDisplayValue("/models");
  fireEvent.click(screen.getByRole("button", { name: t("models_folder_open") }));
  const dialog = within(await screen.findByRole("dialog", { name: t("models_folder_title") }));
  expect(await dialog.findByText(t("models_folder_files", 2, "3 GiB"))).toBeTruthy();
  expect(mocks.pickFolder).toHaveBeenCalledWith("models", "/models", true);
  fireEvent.click(dialog.getByRole("button", { name: t("folder_move_start") }));
  await waitFor(() => expect(mocks.moveModels).toHaveBeenCalledWith("/Volumes/External/Models"));
  await screen.findByDisplayValue("/Volumes/External/Models");
  expect(screen.queryByRole("dialog", { name: t("models_folder_title") })).toBeNull();
  fireEvent.submit(screen.getByRole("button", { name: t("save") }).closest("form")!);
  await waitFor(() => expect(callbacks.onClose).toHaveBeenCalledOnce());
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it("moves tracks and Flash results out of the data folder and offers the way back", async () => {
  mocks.settings.mockResolvedValue({ ...settings, media_dir_default: "/data" });
  mocks.pickFolder.mockResolvedValueOnce("/Volumes/External/Media");
  mocks.previewMediaFolder.mockResolvedValue({ files: 2, bytes: 3 * 1024 ** 3, existing: 0, copy_required: false, free_bytes: null, can_move: true });
  mocks.moveMedia.mockImplementation(async (folder: string) => ({ ...settings, media_dir: folder || "/data" }));
  render(view());
  goTo("library");
  await screen.findByDisplayValue("/data");
  expect(screen.queryByRole("button", { name: t("media_folder_reset") })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: t("media_folder_open") }));
  await screen.findByText(t("media_folder_files", 2, "3 GiB"));
  fireEvent.click(screen.getByRole("button", { name: t("folder_move_start") }));
  await screen.findByDisplayValue("/Volumes/External/Media");
  expect(mocks.pickFolder).toHaveBeenCalledWith("media", "/data", true);
  fireEvent.click(await screen.findByRole("button", { name: t("media_folder_reset") }));
  await screen.findByText(t("media_folder_files", 2, "3 GiB"));
  fireEvent.click(screen.getByRole("button", { name: t("folder_move_start") }));
  await screen.findByDisplayValue("/data");
  expect(mocks.moveMedia.mock.calls).toEqual([["/Volumes/External/Media"], [""]]);
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it("opens the configured song folder and reports failure without closing the dialog", async () => {
  mocks.openSongsFolder.mockResolvedValueOnce(undefined).mockRejectedValueOnce(new Error("missing"));
  render(view());
  goTo("library");
  const button=await screen.findByRole("button",{name:"Open folder"});
  fireEvent.click(button);
  await waitFor(()=>expect(mocks.openSongsFolder).toHaveBeenCalledOnce());
  await waitFor(()=>expect((button as HTMLButtonElement).disabled).toBe(false));
  fireEvent.click(button);
  expect((await screen.findByRole("alert")).textContent).toBe("Could not open the folder.");
  expect(screen.getByRole("dialog")).toBeTruthy();expect(callbacks.onClose).not.toHaveBeenCalled();
});

it("dismisses with Escape from an edited field without saving the draft", async () => {
  render(view());
  const timeout = await screen.findByRole("spinbutton");
  fireEvent.change(timeout, {target:{value:"75"}});
  fireEvent.keyDown(timeout, {key:"Escape",code:"Escape"});
  expect(callbacks.onClose).toHaveBeenCalledOnce();
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it("dismisses on a backdrop click but ignores padding and a drag starting inside", async () => {
  render(view());await screen.findByRole("spinbutton");
  const dialog=screen.getByRole("dialog");
  vi.spyOn(dialog,"getBoundingClientRect").mockReturnValue({left:100,right:500,top:100,bottom:600} as DOMRect);
  fireEvent.pointerDown(dialog,{clientX:110,clientY:110});fireEvent.click(dialog,{clientX:110,clientY:110});
  fireEvent.pointerDown(dialog,{clientX:110,clientY:110});fireEvent.click(dialog,{clientX:10,clientY:10});
  expect(callbacks.onClose).not.toHaveBeenCalled();
  fireEvent.pointerDown(dialog,{clientX:10,clientY:10});fireEvent.click(dialog,{clientX:10,clientY:10});
  expect(callbacks.onClose).toHaveBeenCalledOnce();expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it("blocks Escape, native cancel and backdrop dismissal while a settings save is running", async () => {
  let finish!:(value:Settings)=>void;
  mocks.saveSettings.mockImplementationOnce(()=>new Promise<Settings>(resolve=>{finish=resolve;}));
  render(view());const timeout=await screen.findByRole("spinbutton");
  fireEvent.change(timeout,{target:{value:"75"}});
  fireEvent.submit(screen.getByRole("button",{name:t("save")}).closest("form")!);
  await waitFor(()=>expect(finish).toBeTypeOf("function"));
  const dialog=screen.getByRole("dialog");
  vi.spyOn(dialog,"getBoundingClientRect").mockReturnValue({left:100,right:500,top:100,bottom:600} as DOMRect);
  fireEvent.keyDown(timeout,{key:"Escape",code:"Escape"});
  fireEvent(dialog,new Event("cancel",{cancelable:true}));
  fireEvent.pointerDown(dialog,{clientX:10,clientY:10});fireEvent.click(dialog,{clientX:10,clientY:10});
  expect(callbacks.onClose).not.toHaveBeenCalled();
  await act(async()=>finish({...settings,timeout_minutes:75}));
  await waitFor(()=>expect(callbacks.onClose).toHaveBeenCalledOnce());
});

it("keeps MCP application separate from other draft settings and blocks dismissal while it is pending", async () => {
  let finish!: (value: object) => void;
  mocks.saveMcpSettings.mockReturnValue(new Promise(resolve => { finish = resolve; }));
  render(view());
  const timeout = await screen.findByRole("spinbutton");
  fireEvent.change(timeout, { target: { value: "75" } });
  goTo("mcp");
  fireEvent.click(await screen.findByRole("switch", { name: t("mcp_enable") }));
  fireEvent.click(screen.getByRole("button", { name: t("mcp_apply") }));
  await waitFor(() => expect(mocks.saveMcpSettings).toHaveBeenCalledWith({ enabled: true, port: 0, scope: "local" }));
  fireEvent.keyDown(timeout, { key: "Escape" });
  fireEvent(screen.getByRole("dialog"), new Event("cancel", { cancelable: true }));
  fireEvent.submit(screen.getByRole("button", { name: t("save") }).closest("form")!);
  expect(callbacks.onClose).not.toHaveBeenCalled();
  expect(mocks.saveSettings).not.toHaveBeenCalled();
  await act(async () => finish({ enabled: true, port: 0, scope: "local", urls: [], running: true, url: "http://127.0.0.1:32123/mcp", config_path: "/data/mcp.json", client_config: "{}", managed_by_environment: false, error: null }));
  expect((timeout as HTMLInputElement).value).toBe("75");
  fireEvent.submit(screen.getByRole("button", { name: t("save") }).closest("form")!);
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ timeout_minutes: 75 }));
  expect(mocks.saveMcpSettings).toHaveBeenCalledTimes(1);
});

it("does not save an unapplied MCP draft when the other settings are saved", async () => {
  render(view()); await screen.findByRole("spinbutton");
  goTo("mcp");
  fireEvent.click(await screen.findByRole("switch", { name: t("mcp_enable") }));
  fireEvent.change(screen.getByRole("textbox", { name: t("mcp_port") }), { target: { value: "bad port" } });
  fireEvent.submit(screen.getByRole("button", { name: t("save") }).closest("form")!);
  await waitFor(() => expect(callbacks.onClose).toHaveBeenCalledOnce());
  expect(mocks.saveMcpSettings).not.toHaveBeenCalled();
});

it("applies MCP from the port field with Enter without submitting the outer settings form", async () => {
  mocks.saveMcpSettings.mockResolvedValue({ enabled: true, port: 32123, scope: "local", urls: ["http://127.0.0.1:32123/mcp"], running: true, url: "http://127.0.0.1:32123/mcp", config_path: "/data/mcp.json", client_config: "{}", managed_by_environment: false, error: null });
  render(view()); await screen.findByRole("spinbutton");
  goTo("mcp");
  fireEvent.click(await screen.findByRole("switch", { name: t("mcp_enable") }));
  const input = screen.getByRole("textbox", { name: t("mcp_port") });
  fireEvent.change(input, { target: { value: "32123" } });
  const key = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
  fireEvent(input, key);
  expect(key.defaultPrevented).toBe(true);
  await waitFor(() => expect(mocks.saveMcpSettings).toHaveBeenCalledWith({ enabled: true, port: 32123, scope: "local" }));
  expect(mocks.saveSettings).not.toHaveBeenCalled();
  expect(callbacks.onClose).not.toHaveBeenCalled();
});

it("shows one settings page at a time and marks the selected navigation entry", async () => {
  render(view());
  await screen.findByRole("spinbutton");
  const navigation = screen.getByRole("navigation", { name: t("settings_title") });
  expect(navigation.querySelectorAll("button")).toHaveLength(13);
  expect(screen.getByRole("button", { name: t("settings_page_generation") }).getAttribute("aria-current")).toBe("page");
  expect(screen.queryByRole("button", { name: t("settings_open_folder") })).toBeNull();
  expect(screen.queryByRole("switch", { name: t("remote") })).toBeNull();
  expect(screen.queryByRole("combobox", { name: t("lm_dev") })).toBeNull();
  expect(screen.queryByRole("switch", { name: t("expert_mode") })).toBeNull();
  goTo("phone");
  expect(screen.getByRole("switch", { name: t("remote") })).toBeTruthy();
  expect(screen.queryByRole("spinbutton")).toBeNull();
  expect(screen.getByRole("button", { name: t("settings_page_phone") }).getAttribute("aria-current")).toBe("page");
  expect(screen.getByRole("button", { name: t("settings_page_generation") }).hasAttribute("aria-current")).toBe(false);
  expect(screen.getByRole("button", { name: t("save") })).toBeTruthy();
});

it("preserves edits across pages and saves the shared draft from any page", async () => {
  render(view());
  fireEvent.change(await screen.findByRole("spinbutton"), { target: { value: "75" } });
  expect(screen.getByText(t("settings_unsaved"))).toBeTruthy();
  goTo("library");
  fireEvent.change(screen.getByRole("combobox", { name: t("download_default") }), { target: { value: "mp3" } });
  goTo("general");
  fireEvent.click(screen.getByRole("switch", { name: t("expert_mode") }));
  goTo("about");
  expect(screen.getByRole("button", { name: t("upd_check") })).toBeTruthy();
  expect(mocks.checkUpdate).not.toHaveBeenCalled();
  goTo("generation");
  expect((screen.getByRole("spinbutton") as HTMLInputElement).value).toBe("75");
  goTo("library");
  expect((screen.getByRole("combobox", { name: t("download_default") }) as HTMLSelectElement).value).toBe("mp3");
  fireEvent.submit(screen.getByRole("button", { name: t("save") }).closest("form")!);
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ timeout_minutes: 75, export_format: "mp3", expert_mode: true }));
});

it("retains the independent MCP draft while navigating without applying it", async () => {
  render(view()); await screen.findByRole("spinbutton");
  goTo("mcp");
  fireEvent.change(await screen.findByRole("textbox", { name: t("mcp_port") }), { target: { value: "32124" } });
  fireEvent.click(screen.getByRole("switch", { name: t("mcp_enable") }));
  goTo("appearance"); goTo("mcp");
  expect((screen.getByRole("textbox", { name: t("mcp_port") }) as HTMLInputElement).value).toBe("32124");
  expect((screen.getByRole("switch", { name: t("mcp_enable") }) as HTMLInputElement).checked).toBe(true);
  expect(mocks.mcpSettings).toHaveBeenCalledOnce();
  expect(mocks.saveMcpSettings).not.toHaveBeenCalled();
});

it("reveals a hidden page when its draft contains an invalid field", async () => {
  render(view());
  fireEvent.change(await screen.findByRole("spinbutton"), { target: { value: "0" } });
  goTo("library");
  const form = screen.getByRole("button", { name: t("save") }).closest("form")!;
  act(() => { expect(form.checkValidity()).toBe(false); });
  expect(screen.getByRole("spinbutton")).toBeTruthy();
  expect(screen.getByRole("button", { name: t("settings_page_generation") }).getAttribute("aria-current")).toBe("page");
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it("applies the appearance layout immediately and dismisses with the close control", async () => {
  render(view()); await screen.findByRole("spinbutton");
  goTo("appearance");
  expect(screen.getByRole("button", { name: t("vt_auto") }).getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(screen.getByRole("button", { name: t("side") }));
  expect(callbacks.onLayoutChange).toHaveBeenCalledWith("side");
  expect(mocks.saveSettings).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: t("desktop_close") }));
  expect(callbacks.onClose).toHaveBeenCalledOnce();
});

it("offers the build themes and saves a selection immediately without committing the settings draft", async () => {
  const dialog = render(view());
  fireEvent.change(await screen.findByRole("spinbutton"), { target: { value: "75" } });
  goTo("appearance");
  const themes = within(screen.getByRole("group", { name: "Theme" }));
  const offered = (group: string) => within(themes.getByRole("group", { name: group })).getAllByRole("radio").map(radio => radio.closest("label")!.textContent);
  expect(offered("Release themes")).toEqual([...hasObserver ? ["The Observer 0.6.0"] : [], "CyberTek 0.5.0", "Feenwald 0.3.0"]);
  expect(offered("Standard themes")).toEqual(["Classic", "Light", "Dark", "Pink", "Green", "Triphop", "Techno Bunker", "Lofi", "Dev", "Nightly"]);
  expect(themes.getByRole<HTMLInputElement>("radio", { name: "Classic" }).checked).toBe(true);
  const forest = themes.getByRole<HTMLInputElement>("radio", { name: "Feenwald 0.3.0" });
  fireEvent.click(forest);
  expect(forest.checked).toBe(true);
  expect(document.documentElement.dataset.theme).toBe("fairy-forest");
  expect(localStorage.getItem("desktop_theme")).toBe("fairy-forest");
  goTo("generation");
  expect(screen.getByRole<HTMLInputElement>("spinbutton").value).toBe("75");
  fireEvent.click(screen.getByRole("button", { name: t("cancel") }));
  dialog.rerender(view(false));
  expect(document.documentElement.dataset.theme).toBe("fairy-forest");
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it.runIf(hasObserver)("applies Observer choices immediately through the appearance button groups", async () => {
  render(view());
  await screen.findByRole("spinbutton");
  goTo("appearance");
  fireEvent.click(screen.getByRole("radio", { name: "The Observer 0.6.0" }));
  for (const [label, option] of [["Mood", "Morning"], ["Transparency", "Clear"], ["Motion", "Still"]]) {
    const group = within(screen.getByRole("group", { name: label }));
    const button = group.getByRole("button", { name: option });
    fireEvent.click(button);
    expect(group.getAllByRole("button", { pressed: true })).toEqual([button]);
  }
  expect(JSON.parse(localStorage.getItem("desktop_observer")!)).toEqual({ mood: "morning", glass: "clear", motion: "still" });
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

function mockThemeImage() {
  const close = vi.fn();
  const decode = vi.fn().mockResolvedValue({ width: 4000, height: 3000, close });
  vi.stubGlobal("createImageBitmap", decode);
  spyOnCanvas2D().mockReturnValue({
    fillRect: vi.fn(), drawImage: vi.fn(), getImageData: () => ({ data: new Uint8ClampedArray([140, 87, 35, 255]) }),
  } as unknown as CanvasRenderingContext2D);
  const encode = vi.spyOn(HTMLCanvasElement.prototype, "toDataURL").mockReturnValue("data:image/jpeg;base64,/9g=");
  return { decode, encode, close };
}

it("applies, replaces, switches back to, and removes a custom background from Appearance", async () => {
  const { encode, close } = mockThemeImage();
  render(view());
  await screen.findByRole("spinbutton");
  goTo("appearance");
  const group = screen.getByRole("group", { name: t("settings_theme") });
  const image = { name: t("settings_theme_image") };
  const custom = () => within(group).getByRole<HTMLInputElement>("radio", image);
  const input = group.querySelector<HTMLInputElement>('input[type="file"]')!;
  const root = document.documentElement;
  expect(within(group).queryByRole("radio", image)).toBeNull();
  const balanceName = { name: t("settings_theme_image_balance") };
  expect(within(group).queryByRole("slider", balanceName)).toBeNull();

  const pick = vi.spyOn(input, "click");
  fireEvent.click(within(group).getByRole("button", { name: t("settings_theme_image_pick") }));
  fireEvent.click(within(group).getByRole("button", image));
  expect(pick).toHaveBeenCalledTimes(2);
  expect(root.dataset.theme).not.toBe("custom-image");
  fireEvent.change(input, { target: { files: [new File(["image"], "Autumn.png")] } });
  await within(group).findByText("Autumn.png");
  expect(custom().checked).toBe(true);
  expect(root.dataset.theme).toBe("custom-image");
  expect(root.style.getPropertyValue("--image-theme-wallpaper")).toBe('url("data:image/jpeg;base64,/9g=")');
  expect(root.style.getPropertyValue("--image-theme-fill")).toMatch(/^#[0-9a-f]{6}$/);
  expect(localStorage.getItem("desktop_theme")).toBe("custom-image");

  const detected = within(group).getByRole("list", { name: t("settings_theme_image_detected_colors") });
  expect(within(detected).getByText("#8C5723")).toBeTruthy();
  expect(within(detected).getByText("100%")).toBeTruthy();
  const applied = within(group).getByRole("list", { name: t("settings_theme_image_applied_colors") });
  const buttonColor = within(applied).getByText(t("settings_theme_image_color_control")).closest("li")!;
  expect(within(buttonColor).getByText(root.style.getPropertyValue("--image-theme-fill").toUpperCase())).toBeTruthy();

  const slider = within(group).getByRole<HTMLInputElement>("slider", balanceName);
  expect(slider.value).toBe("50");
  const savedImage = localStorage.getItem("desktop_theme_image");
  fireEvent.change(slider, { target: { value: "100" } });
  expect(root.style.getPropertyValue("--image-theme-scrim")).toContain("/ 0.85");
  expect(localStorage.getItem("desktop_theme_image_balance")).toBe("100");
  expect(localStorage.getItem("desktop_theme_image")).toBe(savedImage);
  expect(within(buttonColor).getByText(root.style.getPropertyValue("--image-theme-fill").toUpperCase())).toBeTruthy();

  encode.mockReturnValueOnce("data:image/jpeg;base64,/9k=");
  fireEvent.change(input, { target: { files: [new File(["image"], "Dusk.webp")] } });
  await within(group).findByText("Dusk.webp");
  expect(close).toHaveBeenCalledTimes(2);
  expect(root.style.getPropertyValue("--image-theme-wallpaper")).toContain("/9k=");
  expect(localStorage.getItem("desktop_theme_image")).toContain("Dusk.webp");
  expect(slider.value).toBe("100");

  fireEvent.click(within(group).getByRole("radio", { name: "Feenwald 0.3.0" }));
  expect(root.dataset.theme).toBe("fairy-forest");
  fireEvent.click(custom());
  expect(root.dataset.theme).toBe("custom-image");

  fireEvent.click(within(group).getByRole("button", { name: t("settings_theme_image_remove") }));
  expect(within(group).queryByRole("radio", image)).toBeNull();
  expect(root.dataset.theme).toBe("classic");
  expect(root.style.getPropertyValue("--image-theme-wallpaper")).toBe("");
  expect(localStorage.getItem("desktop_theme_image")).toBeNull();
  expect(within(group).queryByRole("slider", balanceName)).toBeNull();
  expect(mocks.saveSettings).not.toHaveBeenCalled();
});

it("extracts the visible palette from the saved background without asking for the file again", async () => {
  mockThemeImage();
  vi.spyOn(HTMLImageElement.prototype, "decode").mockResolvedValue(undefined);
  const image = {
    name: "Previous.jpg", dataUrl: "data:image/jpeg;base64,/9g=",
    colors: { base: [50, 50, 50], primary: [50, 50, 50], secondary: [50, 50, 50] },
  };
  localStorage.setItem("desktop_theme", "custom-image");
  localStorage.setItem("desktop_theme_image_balance", "73");
  localStorage.setItem("desktop_theme_image", JSON.stringify(image));
  restoreTheme();
  render(view());
  await screen.findByRole("spinbutton");
  goTo("appearance");
  const detected = screen.getByRole("list", { name: t("settings_theme_image_detected_colors") });
  await within(detected).findByText("#8C5723");
  expect(within(detected).getByText("100%")).toBeTruthy();
  expect(JSON.parse(localStorage.getItem("desktop_theme_image")!)).toMatchObject({
    dataUrl: image.dataUrl, swatches: [{ color: [140, 87, 35], share: 1 }],
  });
  expect(screen.getByRole<HTMLInputElement>("slider", { name: t("settings_theme_image_balance") }).value).toBe("73");
});

it("keeps the selected theme when the background is unreadable or the local save fails", async () => {
  const { decode } = mockThemeImage();
  decode.mockRejectedValueOnce(new Error("broken image"));
  render(view());
  await screen.findByRole("spinbutton");
  goTo("appearance");
  const group = screen.getByRole("group", { name: t("settings_theme") });
  const input = group.querySelector<HTMLInputElement>('input[type="file"]')!;
  fireEvent.click(within(group).getByRole("radio", { name: "Feenwald 0.3.0" }));

  const files = [new File(["image"], "Background.jpg")];
  fireEvent.change(input, { target: { files } });
  await within(group).findByText(t("settings_theme_image_invalid"));
  const storage = localStorage;
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => storage.getItem(key),
    setItem: (key: string, value: string) => {
      if (key === "desktop_theme_image") throw new DOMException("Storage is full", "QuotaExceededError");
      storage.setItem(key, value);
    },
  });
  fireEvent.change(input, { target: { files } });
  await within(group).findByText(t("settings_theme_image_storage"));
  expect(document.documentElement.dataset.theme).toBe("fairy-forest");
  expect(localStorage.getItem("desktop_theme")).toBe("fairy-forest");
  expect(localStorage.getItem("desktop_theme_image")).toBeNull();
});

it("starts a reopened dialog on generation with a fresh settings draft", async () => {
  const mounted = render(view());
  fireEvent.change(await screen.findByRole("spinbutton"), { target: { value: "75" } });
  goTo("library");
  mounted.rerender(view(false)); mounted.rerender(view());
  expect((await screen.findByRole("spinbutton") as HTMLInputElement).value).toBe("60");
  expect(screen.queryByText(t("settings_unsaved"))).toBeNull();
  expect(screen.getByRole("button", { name: t("settings_page_generation") }).getAttribute("aria-current")).toBe("page");
});

it("checks the selected update stream, clears the previous result and saves the stream", async () => {
  mocks.checkUpdate.mockResolvedValue({ available: false, current: "0.2.0" });
  render(view());
  await screen.findByRole("spinbutton");
  goTo("about");
  const select = screen.getByRole<HTMLSelectElement>("combobox", { name: t("upd_stream") });
  const check = screen.getByRole("button", { name: t("upd_check") });
  expect(select.value).toBe("stable");
  fireEvent.change(select, { target: { value: "daily" } });
  fireEvent.click(check);
  expect(await screen.findByText(t("upd_no_build"))).toBeTruthy();
  expect(mocks.checkUpdate).toHaveBeenCalledWith("daily");
  fireEvent.change(select, { target: { value: "develop" } });
  expect(screen.queryByText(t("upd_no_build"))).toBeNull();
  fireEvent.submit(screen.getByRole("button", { name: t("save") }).closest("form")!);
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ update_stream: "develop" }));
});

it.each([
  { stream: "daily", version: "0.2.0 (daily-289)", label: "Daily" },
  { stream: "develop", version: "0.2.0 (develop-288)", label: "Develop" },
] as const)("shows the installed $label build before checking for updates", async ({ stream, version, label }) => {
  mocks.settings.mockResolvedValue({ ...settings, update_stream: stream });
  render(view(true, undefined, { stream, version }));
  await screen.findByRole("spinbutton");
  goTo("about");
  expect(screen.getByText(`${version} · ${label}`)).toBeTruthy();
  expect(screen.getByRole<HTMLSelectElement>("combobox", { name: t("upd_stream") }).value).toBe(stream);
  expect(mocks.checkUpdate).not.toHaveBeenCalled();
});

it.each(["0.2.0", "0.1.9"])("offers Stable %s as a return from Daily and keeps the installed build visible", async latest => {
  const version = "0.2.0 (daily-289)";
  const url = `https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/v${latest}/Music-Generator-${latest}-windows-x64.zip`;
  mocks.settings.mockResolvedValue({ ...settings, update_stream: "daily" });
  mocks.checkUpdate.mockResolvedValue({ available: true, current: version, latest, url, return_to_stable: true });
  vi.mocked(openUrl).mockResolvedValue(undefined);
  render(view(true, undefined, { stream: "daily", version }));
  await screen.findByRole("spinbutton");
  goTo("about");
  fireEvent.change(screen.getByRole("combobox", { name: t("upd_stream") }), { target: { value: "stable" } });
  fireEvent.click(screen.getByRole("button", { name: t("upd_check") }));
  expect(await screen.findByText(`Return to Stable · ${version} → ${latest}`)).toBeTruthy();
  expect(screen.getByText(`${version} · Daily`)).toBeTruthy();
  expect(mocks.checkUpdate).toHaveBeenCalledWith("stable");
  fireEvent.click(screen.getByRole("button", { name: t("download") }));
  expect(openUrl).toHaveBeenCalledWith(url);
  fireEvent.click(screen.getByRole("button", { name: t("save") }));
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledWith({ update_stream: "stable" }));
});

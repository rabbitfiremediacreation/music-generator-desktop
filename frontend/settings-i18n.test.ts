// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { createElement } from "react";
import { act, cleanup, render, screen } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { LANGS } from "./locales";
import { I18N, setLang } from "./i18n.js";
import { settingsKeys, settingsTranslations } from "./desktop-i18n";
import { xlMemoryHints } from "./model-i18n";
import { SettingsDialog } from "./react/settings/SettingsDialog";
import { I18nProvider } from "./react/i18n";
import { setupFixture } from "./react/setup/fixtures";
import { modelSettingsTranslations, settingsPageKeys, settingsPageTranslations } from "./settings-i18n";
import { modelBrowserKeys } from "./model-browser-i18n";
import { modelGuidanceTranslations } from "./model-guidance-i18n";
import { modelInventoryKeys } from "./model-inventory-i18n";
import { modelFolderHints } from "./model-folder-i18n";
import { themeImageKeys } from "./theme-image-i18n";
import { observerKeys } from "./observer/i18n";
import { cyberKeys } from "./cybertek/i18n";
import { labsKeys } from "./labs-i18n";
import { soundEffectsTranslations } from "./labs/sound-effects-i18n";
import { modelRunTranslations } from "./model-runs-i18n";
const mocks = vi.hoisted(() => ({ settings: vi.fn(), saveSettings: vi.fn() }));
vi.mock("./backend", () => ({ backend: mocks }));

beforeEach(() => { vi.resetAllMocks(); setLang("de"); HTMLDialogElement.prototype.showModal = function () { this.open = true; }; });
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it("provides every new message in all registered languages", () => {
  expect(Object.keys(settingsTranslations).sort()).toEqual(Object.keys(LANGS).sort());
  expect(Object.keys(xlMemoryHints).sort()).toEqual(Object.keys(LANGS).sort());
  expect(Object.keys(settingsPageTranslations).sort()).toEqual(Object.keys(LANGS).sort());
  expect(Object.keys(modelSettingsTranslations).sort()).toEqual(Object.keys(LANGS).sort());
  expect(Object.keys(modelFolderHints).sort()).toEqual(Object.keys(LANGS).sort());
  for (const language of Object.keys(LANGS)) {
    const messages = (I18N as Record<string, Record<string, unknown>>)[language];
    for (const key of [...settingsKeys, ...settingsPageKeys, ...modelBrowserKeys, ...modelInventoryKeys, ...Object.keys(modelGuidanceTranslations.en), ...themeImageKeys, ...cyberKeys, ...observerKeys, ...labsKeys, ...Object.keys(modelRunTranslations.en), ...Object.keys(soundEffectsTranslations.en), ...Object.keys(modelSettingsTranslations.en), "settings_saving", "settings_theme", "settings_theme_hint", "settings_titlebar_design", "creator_xl_ram_hint", "integrated_gpu_hint", "settings_models_folder_hint"]) expect(messages[key], `${language}:${key}`).toBeTruthy();
    for (const key of ["creator_manage_models", "desktop_manage", "desktop_manage_hint", "upd_return_to_stable"]) expect(messages[key], `${language}:${key}`).toBeTruthy();
    expect(messages.desktop_xl_missing).toContain(messages.creator_manage_models);
  }
});

it("switches the settings heading and live loading message without restarting the read", async () => {
  mocks.settings.mockReturnValue(new Promise(() => {}));
  render(createElement(QueryClientProvider, { client: new QueryClient() }, createElement(I18nProvider, null, createElement(SettingsDialog, {
    open: true, layout: "auto", build: setupFixture.installed_build, platform: "macos", onClose: vi.fn(), onBusyChange: vi.fn(), modelManager: { selection: null, currentSelection: null, selectionRevision: 0, onUse: vi.fn() }, onMoveLibrary: vi.fn(), onLayoutChange: vi.fn(),
  }))));
  expect(screen.getByText("Einstellungen werden geladen…")).toBeTruthy();
  await act(async () => setLang("en"));
  expect(screen.getByRole("heading", { name: "Settings" })).toBeTruthy();
  expect(screen.getByText("Loading settings…")).toBeTruthy();
  expect(mocks.settings).toHaveBeenCalledTimes(1);
});

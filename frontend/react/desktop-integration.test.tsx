// @vitest-environment happy-dom
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { createMemoryHistory } from "@tanstack/react-router";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import source from "../../models/catalog.json";
import { DesktopApp, createAppRouter } from "./app";
import { createAppQueryClient } from "./data";
import { setupFixture, standard } from "./setup/fixtures";
import { profileKey } from "../creator-models";
import { setLang, t } from "../i18n.js";
import type { BackendStatus, GenerationFormPreferences, Settings, SettingsPatch, Song } from "../types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn(), nativeClose: vi.fn(), offNative: vi.fn(), confirm: vi.fn(), message: vi.fn(), openUrl: vi.fn(), checkUpdate: vi.fn(), saveSettings: vi.fn(), savePreferences: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({ onCloseRequested: mocks.nativeClose, minimize: vi.fn(), toggleMaximize: vi.fn() }) }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: mocks.confirm, message: mocks.message, open: vi.fn(), save: vi.fn() }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: mocks.openUrl }));

const handlers = new Map<string, (event: { payload?: unknown }) => void>();
const defaults: GenerationFormPreferences = { duration: 90, bpm: 0, inference_steps: 30, lm_temperature: 1.2, variants: 2 };
const observed: BackendStatus = { state: "running", synthesis: { state: "confirmed", backend: "metal", device: "MTL0", reason: null }, language_model: { state: "confirmed", backend: "cpu", device: "CPU", reason: "cpu_requested" } };
let settings: Settings;
let backendStatus: BackendStatus;
let queueActive = false;
const songs: Song[] = (["done", "error"] as const).map(status => ({ id: status, group_id: status, title: `${status} song`, caption: "A saved song", letter: "A", created_at: "2026-10-27T10:00:00Z", finished_at: null, status, message: null, lyrics: "[Instrumental]", seed: 42, params: { prompt: "A saved song", duration: 30, inference_steps: 30, model_selection: standard }, result_meta: null, file: status === "done" ? "done.wav" : null, audio_missing: false, favorite: false, folder_id: null, path: status === "done" ? "/songs/done.wav" : null }));
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command);
beforeEach(() => {
  vi.resetAllMocks(); handlers.clear(); localStorage.clear(); setLang("en");
  settings = { ...setupFixture.settings, setup_complete: true, recommended_profiles: [standard] };
  backendStatus = structuredClone(observed); queueActive = false;
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { this.open = false; };
  mocks.confirm.mockResolvedValue(true); mocks.message.mockResolvedValue("Ok"); mocks.openUrl.mockResolvedValue(undefined); mocks.savePreferences.mockResolvedValue(undefined);
  mocks.nativeClose.mockResolvedValue(mocks.offNative);
  mocks.listen.mockImplementation(async (name, handler) => { handlers.set(name, handler); return () => { if (handlers.get(name) === handler) handlers.delete(name); }; });
  mocks.saveSettings.mockImplementation(async (values: SettingsPatch) => { settings = { ...settings, ...values }; return { ...settings }; });
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "bootstrap") return { ...setupFixture, needs_setup: !settings.setup_complete, settings };
    if (name === "get_settings") return { ...settings };
    if (name === "phone_access_status") return { enabled: false, addresses: [] };
    if (name === "check_update") return mocks.checkUpdate(args.stream);
    if (name === "save_settings") return mocks.saveSettings(args.values);
    if (name === "generation_policy") return { backend: "gpu", detected_backend: "metal", cpu_iteration_behavior: "ask", recommended_steps: 80, defaults };
    if (name === "get_generation_form_preferences") return { ...defaults };
    if (name === "save_generation_form_preferences") return mocks.savePreferences(args.values);
    if (name === "list_song_page") return {songs,total:songs.length};
    if (name === "list_folders") return { folders: [], all: 2, none: 2 };
    if (name === "queue") return { running: queueActive ? [{ id: "active", caption: "A song", message: null, kind: "song" }] : [], queued: 0, active: queueActive, progress: null, library: { count: 2, bytes: 100 } };
    if (name === "work_queue") return { jobs: [], progress: null, downloads: [], download_limit: 4 };
    if (name === "health") return { ok: true, backend_status: backendStatus };
    if (name === "discover_hugging_face_models") return { candidates: [], unavailable_repositories: [] };
    if (name === "generate") return { ids: ["new"] };
    if (name === "song_text_budget") return { text: null, text_from_plan: false, plan_caption: null, description: null, negative_prompt: null, description_tokens: null };
    if (name === "retry_song") return songs[1];
    if (name === "model_catalog") return { ...source, expert_mode: false, selection: standard, recommended_profiles: [standard], hardware: setupFixture.hardware, free_bytes: null, models_dir: "/models", busy: false, title_model: { ...setupFixture.title_model, verified: true, present: true, partial_bytes: 0 }, models: source.models.map(model => ({ ...model, verified: true, present: true, partial_bytes: 0 })) };
    if (name === "select_models" || name === "use_models") return args.selection;
    if (name === "startup_show_main" || name === "startup_complete" || name === "exit_app" || name === "configure_app_menu" || name === "open_songs_folder") return undefined;
    throw new Error(`Unexpected command ${name}`);
  });
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); });

async function mount() {
  const client = createAppQueryClient();
  const router = createAppRouter(client, createMemoryHistory({ initialEntries: ["/studio"] }));
  const view = render(<DesktopApp client={client} router={router} />);
  const prompt = await screen.findByRole("textbox", { name: "Prompt" });
  await waitFor(() => expect((prompt as HTMLTextAreaElement).disabled).toBe(false));
  await waitFor(() => expect(calls("startup_complete")).toHaveLength(1));
  // Happy DOM incorrectly reports stepMismatch for the valid temperature 1.2 / 0.05.
  prompt.closest("form")!.noValidate = true;
  return { ...view, router, prompt, form: prompt.closest("form")! };
}
async function attemptAll(form: HTMLFormElement) {
  fireEvent.submit(form);
  fireEvent.keyDown(document, { code: "KeyG", key: "g", altKey: true });
  const row = within(screen.getByText("done song A").closest("article")!);
  fireEvent.click(row.getByRole("button", { name: t("song_actions") }));
  fireEvent.click(screen.getByRole("menuitem", { name: t("more") }));
  fireEvent.click(within(screen.getByText("error song A").closest("article")!).getByRole("button", { name: t("retry") }));
  await act(async () => { await Promise.resolve(); });
}
async function menuAction(payload: string) {
  await act(async () => handlers.get("app-menu-action")!({ payload }));
}
it("blocks all generation entrypoints in Settings and releases them after Cancel", async () => {
  const { form } = await mount();
  fireEvent.click(screen.getByRole("button", { name: t("settings_title") }));
  await screen.findByRole("dialog"); await attemptAll(form);
  expect(calls("generate")).toHaveLength(0); expect(calls("retry_song")).toHaveLength(0);
  fireEvent.click(screen.getByRole("button", { name: t("cancel") }));
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  fireEvent.submit(form);
  await waitFor(() => expect(calls("generate")).toHaveLength(1));
});
it.each(["shortcut", "menu"])("opens Settings from the macOS %s and preserves edits on repeated requests", async entry => {
  const { prompt } = await mount();
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("configure_app_menu", { labels: expect.objectContaining({ settings: "Settings…" }), enabled: expect.arrayContaining(["settings"]) }));
  const open = async () => {
    if (entry === "shortcut") fireEvent.keyDown(prompt, { key: ",", code: "Comma", metaKey: true });
    else await menuAction("settings");
  };
  await open();
  const dialog = await screen.findByRole("dialog", { name: t("settings_title") });
  const timeout = await within(dialog).findByRole("spinbutton", { name: t("timeout") });
  fireEvent.change(timeout, { target: { value: "75" } });
  await open();
  expect(screen.getAllByRole("dialog")).toHaveLength(1);
  expect((within(dialog).getByRole("spinbutton", { name: t("timeout") }) as HTMLInputElement).value).toBe("75");
  expect(calls("save_settings")).toHaveLength(0);
  fireEvent.keyDown(timeout, { key: "Escape" });
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
});
it("links the macOS menu to the studio, song folder, settings pages and documentation", async () => {
  const { prompt } = await mount();
  await menuAction("library");
  expect(document.activeElement).toBe(screen.getByRole("heading", { name: t("library") }));
  await menuAction("creator");
  expect(document.activeElement).toBe(prompt);
  await menuAction("songs-folder");
  expect(calls("open_songs_folder")).toHaveLength(1);
  await menuAction("documentation");
  expect(mocks.openUrl).toHaveBeenCalledWith("https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/main/docs/desktop.md");

  await menuAction("models");
  const dialog = await screen.findByRole("dialog", { name: t("settings_title") });
  expect(within(dialog).getByRole("heading", { name: t("settings_page_models") })).toBeTruthy();
  fireEvent.click(within(dialog).getByRole("button", { name: t("settings_page_generation") }));
  const timeout = await within(dialog).findByRole("spinbutton", { name: t("timeout") });
  fireEvent.change(timeout, { target: { value: "75" } });
  await menuAction("phone");
  expect(within(dialog).getByRole("heading", { name: t("settings_page_phone") })).toBeTruthy();
  expect(screen.getAllByRole("dialog")).toHaveLength(1);
  fireEvent.click(within(dialog).getByRole("button", { name: t("settings_page_generation") }));
  expect((within(dialog).getByRole("spinbutton", { name: t("timeout") }) as HTMLInputElement).value).toBe("75");
  expect(calls("save_settings")).toHaveLength(0);
});
it("uses the saved update channel during setup and lets the user open the available bundle", async () => {
  settings = { ...settings, setup_complete: false, update_stream: "daily" };
  const url = "https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/daily-42/Music-Generator.dmg";
  mocks.checkUpdate.mockResolvedValue({ available: true, current: "0.2.0", latest: "0.2.1", url });
  const client = createAppQueryClient();
  const router = createAppRouter(client, createMemoryHistory({ initialEntries: ["/setup"] }));
  render(<DesktopApp client={client} router={router} />);
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("configure_app_menu", { labels: expect.any(Object), enabled: ["documentation", "updates"] }));
  await menuAction("updates");
  await waitFor(() => expect(mocks.openUrl).toHaveBeenCalledWith(url));
  expect(calls("check_update")).toEqual([["check_update", { stream: null }]]);
  expect(mocks.confirm).toHaveBeenCalledWith("0.2.0 → 0.2.1", expect.objectContaining({ okLabel: t("desktop_download_release") }));
});
it("labels a return to Stable in the native menu confirmation", async () => {
  const url = "https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/v0.2.0/Music-Generator-0.2.0-macos-arm64.zip";
  mocks.checkUpdate.mockResolvedValue({ available: true, return_to_stable: true, current: "0.2.0 (develop-288)", latest: "0.2.0", url });
  await mount();
  await menuAction("updates");
  await waitFor(() => expect(mocks.openUrl).toHaveBeenCalledWith(url));
  expect(mocks.confirm).toHaveBeenCalledWith("Return to Stable · 0.2.0 (develop-288) → 0.2.0", expect.objectContaining({ okLabel: t("download") }));
});
it("lets Sparkle present native updates and ignores duplicate requests while checking", async () => {
  let finish!: (result: unknown) => void;
  mocks.checkUpdate.mockImplementation(() => new Promise(resolve => { finish = resolve; }));
  await mount();
  await menuAction("updates");
  await menuAction("updates");
  expect(calls("check_update")).toHaveLength(1);
  await act(async () => finish({ native: true, available: false, current: "0.2.0" }));
  expect(mocks.confirm).not.toHaveBeenCalled();
  expect(mocks.message).not.toHaveBeenCalled();
});
it.each([false, true])("generates with the current model during a download and preserves a newer song choice=%s", async restore => {
  const xl = { ...standard, synthesis: "acestep-v15-xl-sft-Q8_0.gguf" };
  settings.recommended_profiles = [standard, xl];
  let finish!: (selection: typeof standard) => void;
  const original = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "use_models") return new Promise(resolve => { finish = resolve; });
    const result = await original(name, args);
    return name === "model_catalog" ? { ...result, hardware: { ...result.hardware, ram_bytes: 64 * 1024 ** 3 } } : result;
  });
  const { form } = await mount();
  const creator = screen.getByRole("combobox", { name: t("picker_title") }) as HTMLSelectElement;
  fireEvent.click(screen.getByRole("button", { name: t("picker_choose") }));
  const dialog = await screen.findByRole("dialog", { name: t("settings_title") });
  fireEvent.click(within(dialog).getByRole("button", { name: t("models_add") }));
  const catalogDialog = await screen.findByRole("dialog", { name: t("models_add") });
  await within(catalogDialog).findByRole("group", { name: t("browser_precision") });
  fireEvent.click(within(catalogDialog).getByRole("button", { name: "XL SFT" }));
  fireEvent.click(within(catalogDialog).getByRole("button", { name: t("picker_use") }));
  await waitFor(() => expect(finish).toBeTypeOf("function"));
  fireEvent.keyDown(catalogDialog, { key: "Escape" });
  fireEvent.click(within(dialog).getByRole("button", { name: t("cancel") }));
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  fireEvent.submit(form);
  await waitFor(() => expect(calls("generate")).toHaveLength(1));
  expect(calls("generate")[0][1]).toMatchObject({ request: { model_selection: standard } });
  if (restore) {
    const row = within(screen.getByText("done song A").closest("article")!);
    fireEvent.click(row.getByRole("button", { name: t("song_actions") }));
    fireEvent.click(screen.getByRole("menuitem", { name: t("reuse") }));
  }
  await act(async () => { settings = { ...settings, synthesis_model: xl.synthesis }; finish(xl); });
  await waitFor(() => expect(creator.disabled).toBe(false));
  await waitFor(() => expect(creator.value).toBe(profileKey(restore ? standard : xl)));
});
it("explains moving existing songs on the library settings page and discards cancelled folder edits", async () => {
  await mount();
  expect(await screen.findByText("done song A")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: t("settings_title") }));
  fireEvent.click(await screen.findByRole("button", { name: t("settings_page_library") }));
  const songsPath = await screen.findByRole("textbox", { name: new RegExp(t("songs_dir")) });
  const hint = screen.getByText("Songs are stored outside the app. Changing this folder moves existing songs.");
  expect(songsPath.getAttribute("aria-describedby")?.split(" ")).toContain(hint.id);
  fireEvent.change(songsPath, { target: { value: "/isolated/new-songs" } });
  fireEvent.click(screen.getByRole("button", { name: t("cancel") }));
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  expect(await screen.findByText("done song A")).toBeTruthy();
  expect(calls("setup_models")).toHaveLength(0);
  expect(calls("save_settings")).toHaveLength(0);
  expect(settings.songs_dir).toBe("/songs");
});
it("keeps every generation entrypoint blocked after closing a pending device save", async () => {
  let finish!: (value: Settings) => void;
  mocks.saveSettings.mockImplementationOnce(() => new Promise<Settings>(resolve => { finish = resolve; }));
  const { form } = await mount();
  fireEvent.click(screen.getByRole("button", { name: t("settings_title") }));
  fireEvent.click(await screen.findByRole("button", { name: t("settings_page_llm") }));
  fireEvent.change(await screen.findByRole("combobox", { name: t("lm_dev") }), { target: { value: "cpu" } });
  await waitFor(() => expect(mocks.saveSettings).toHaveBeenCalledTimes(1));
  fireEvent.click(screen.getByRole("button", { name: t("cancel") }));
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  await attemptAll(form);
  expect(calls("generate")).toHaveLength(0); expect(calls("retry_song")).toHaveLength(0);
  await act(async () => { settings = { ...settings, lm_device: "cpu" }; finish(settings); });
  await waitFor(() => expect((within(form).getByRole("button", { name: t("generate_n", 2) }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.keyDown(document, { code: "KeyG", key: "g", altKey: true });
  await waitFor(() => expect(calls("generate")).toHaveLength(1));
});
it("flushes the newest numeric edits before native exit and cleans up close subscriptions", async () => {
  let finish!: () => void;
  mocks.savePreferences.mockImplementationOnce(() => new Promise<void>(resolve => { finish = resolve; }));
  const view = await mount();
  fireEvent.change(within(view.form).getByRole("slider", { name: t("length") }), { target: { value: "600" } });
  await waitFor(() => expect(mocks.savePreferences).toHaveBeenCalledTimes(1));
  fireEvent.change(within(view.form).getByRole("slider", { name: t("versions") }), { target: { value: "9" } });
  const closeEvent = { preventDefault: vi.fn() };
  await act(async () => { mocks.nativeClose.mock.calls[0][0](closeEvent); });
  expect(closeEvent.preventDefault).toHaveBeenCalledTimes(1);
  expect(calls("exit_app")).toHaveLength(0);
  expect(view.form.closest("[inert]")).not.toBeNull();
  await act(async () => finish());
  await waitFor(() => expect(calls("exit_app")).toHaveLength(1));
  expect(mocks.savePreferences).toHaveBeenLastCalledWith({ ...defaults, duration: 600, variants: 9 });
  expect(calls("get_generation_form_preferences")).toHaveLength(1);
  expect(mocks.nativeClose).toHaveBeenCalledTimes(1);
  view.unmount(); expect(mocks.offNative).toHaveBeenCalledTimes(1); expect(handlers.has("request-exit")).toBe(false);
});
it("retries failed preferences when request-exit arrives and permits exit after storage failure", async () => {
  await mount(); mocks.savePreferences.mockRejectedValue(new Error("Disk full"));
  fireEvent.change(screen.getByRole("slider", { name: t("versions") }), { target: { value: "9" } });
  await waitFor(() => expect(mocks.savePreferences).toHaveBeenCalledTimes(1));
  await act(async () => handlers.get("request-exit")!({}));
  await waitFor(() => expect(calls("exit_app")).toHaveLength(1));
  expect(mocks.savePreferences).toHaveBeenCalledTimes(2);
});
it("uses the current app language for the native busy-exit dialog and honors both actions", async () => {
  const { prompt, form } = await mount(); queueActive = true; mocks.confirm.mockResolvedValue(false);
  await act(async () => setLang("de"));
  const closeEvent = { preventDefault: vi.fn() };
  await act(async () => { mocks.nativeClose.mock.calls[0][0](closeEvent); });
  expect(closeEvent.preventDefault).toHaveBeenCalledTimes(1);
  expect(mocks.confirm).toHaveBeenCalledExactlyOnceWith(
    "Es laufen Aufgaben oder Downloads. Beenden? Unfertige Songs werden beim nächsten Start fortgesetzt.",
    { title: "Music Generator", kind: "warning", okLabel: "Beenden", cancelLabel: "Abbrechen" },
  );
  expect(calls("exit_app")).toHaveLength(0); expect(form.inert).toBe(false);
  fireEvent.change(prompt, { target: { value: "Still editable" } });
  expect((prompt as HTMLTextAreaElement).value).toBe("Still editable");

  mocks.confirm.mockResolvedValue(true);
  await act(async () => handlers.get("request-exit")!({}));
  expect(calls("exit_app")).toHaveLength(1);
});
it("keeps detected synthesis availability separate from selected LM device and observed execution", async () => {
  settings.lm_device = "cpu";
  backendStatus = { ...observed, state: "not_started", synthesis: { ...observed.synthesis, state: "not_started", backend: "unknown", device: null } };
  await mount();
  const chip = await screen.findByRole("group", { name: new RegExp(`${t("backend_synthesis")}: Metal`) });
  expect(chip.getAttribute("data-evidence")).toBe("available"); expect(chip.getAttribute("title")).toContain(t("lm_dev_cpu"));
  backendStatus = structuredClone(observed);
  await act(async () => handlers.get("settings-changed")!({}));
  await waitFor(() => expect(chip.getAttribute("data-evidence")).toBe("observed"));
  expect(chip.getAttribute("title")).toContain(t("backend_observed"));
});

it("counts the texts again after the installed models or their folder change", async () => {
  await mount();
  const counted = () => calls("song_text_budget").length;
  await waitFor(() => expect(counted()).toBeGreaterThan(0));
  for (const event of ["models-changed", "settings-changed"]) {
    const before = counted();
    await act(async () => handlers.get(event)!({}));
    await waitFor(() => expect(counted()).toBeGreaterThan(before));
  }
});

it.each(["models-changed", "settings-changed"])("drops a first count that was still running at %s", async event => {
  const usual = mocks.invoke.getMockImplementation()!;
  const count = (used: number) => ({ text: { used, limit: 100, unit: "characters" }, text_from_plan: false, plan_caption: null, description: null, negative_prompt: null, description_tokens: null });
  let changed = false, finishFirst: (budget: unknown) => void = () => {};
  const first = new Promise(resolve => { finishFirst = resolve; });
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name !== "song_text_budget") return usual(name, args);
    return changed ? count(20) : first;
  });
  await mount();
  await waitFor(() => expect(calls("song_text_budget").length).toBeGreaterThan(0));
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 300)); });
  changed = true;
  await act(async () => handlers.get(event)!({}));
  expect((await screen.findAllByText("80 of 100 characters left")).length).toBeGreaterThan(0);
  await act(async () => finishFirst(count(90)));
  expect(screen.queryByText(/10 of 100 characters left/)).toBeNull();
  expect(screen.getAllByText("80 of 100 characters left").length).toBeGreaterThan(0);
});

// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { createMemoryHistory } from "@tanstack/react-router";
import { DesktopApp, createAppRouter } from "../react/app";
import { createAppQueryClient } from "../react/data";
import { catalogFixture, catalogWithFlash } from "../react/models/model-fixtures";
import { setupFixture, standard } from "../react/setup/fixtures";
import { setLang, t } from "../i18n.js";
import { flashSong } from "../flash/test-support";
import type { ModelCatalog, Song } from "../types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn(), close: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({ onCloseRequested: mocks.close }) }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: vi.fn(), open: vi.fn(), save: vi.fn() }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));

const preferences = { duration: 90, bpm: 0, inference_steps: 30, lm_temperature: 1.2, variants: 2 };
let catalog: ModelCatalog, songs: Song[];
let answers: Record<string, () => unknown>;

function withoutModel(): ModelCatalog {
  return { ...catalogFixture, models: catalogFixture.models.map(model => ({ ...model, verified: false, present: false })) };
}

beforeEach(() => {
  vi.resetAllMocks();
  setLang("en");
  catalog = catalogFixture;
  songs = [];
  mocks.listen.mockResolvedValue(() => {});
  mocks.close.mockResolvedValue(() => {});
  answers = {
    bootstrap: () => ({ ...setupFixture, needs_setup: false }),
    get_settings: () => ({ ...setupFixture.settings, recommended_profiles: [standard] }),
    generation_policy: () => ({ backend: "metal", cpu_iteration_behavior: "ask", recommended_steps: 30, defaults: preferences }),
    get_generation_form_preferences: () => preferences,
    model_catalog: () => catalog,
    list_song_page: () => ({ songs, total: songs.length }),
    list_folders: () => ({ folders: [], all: 0, none: 0 }),
    queue: () => ({ running: [], queued: 0, active: false, progress: null, library: { count: 0, bytes: 0 } }),
    work_queue: () => ({ jobs: [], progress: null, downloads: [], download_limit: 4 }),
    completed_work: () => ({ jobs: [], next_offset: null }),
    engine_package_status: () => [{ id: "ace-step", bytes: 0 }],
    health: () => ({ ok: true }),
  };
  mocks.invoke.mockImplementation(async (name: string) => answers[name]?.());
});
afterEach(() => { cleanup(); localStorage.clear(); });

async function mount() {
  const client = createAppQueryClient(), router = createAppRouter(client, createMemoryHistory({ initialEntries: ["/"] }));
  await act(async () => { render(<DesktopApp client={client} router={router} />); await router.load(); });
}
const openEasy = async () => fireEvent.click(await screen.findByRole("button", { name: "Easy" }));
const easyForm = async () => within(await screen.findByRole("region", { name: t("easy_new_song") }));
const calls = (name: string) => mocks.invoke.mock.calls.filter(([command]) => command === name);

it("hides the workspace tabs in Easy and keeps the Advanced draft", async () => {
  await mount();
  const title = await screen.findByRole<HTMLInputElement>("textbox", { name: t("title") });
  fireEvent.change(title, { target: { value: "Keep this draft" } });
  await openEasy();
  const form = await easyForm();
  expect(form.getByRole("textbox", { name: t("prompt") })).toBeTruthy();
  expect(screen.queryByRole("navigation", { name: "Workspace" })).toBeNull();
  expect(screen.queryByRole("textbox", { name: t("title") })).toBeNull();

  fireEvent.click(screen.getByRole("button", { name: "Advanced" }));
  expect(screen.getByRole("navigation", { name: "Workspace" })).toBeTruthy();
  expect(screen.getByRole<HTMLInputElement>("textbox", { name: t("title") }).value).toBe("Keep this draft");
});

it("starts in Easy again after it was chosen", async () => {
  await mount();
  await openEasy();
  cleanup();
  await mount();
  await easyForm();
  expect(screen.getByRole("button", { name: "Easy" }).getAttribute("aria-pressed")).toBe("true");
});

it("generates the requested variants from a prompt with the preselected model", async () => {
  await mount();
  await openEasy();
  const form = await easyForm();
  fireEvent.change(form.getByRole("textbox", { name: t("prompt") }), { target: { value: "A night drive" } });
  fireEvent.change(form.getByRole("slider", { name: t("versions") }), { target: { value: "3" } });
  const generate = form.getByRole<HTMLButtonElement>("button", { name: t("generate_n", 3) });
  await waitFor(() => expect(generate.disabled).toBe(false));
  fireEvent.click(generate);
  await waitFor(() => expect(calls("generate")).toHaveLength(1));
  expect(calls("generate")[0][1]).toMatchObject({ request: { prompt: "A night drive", variants: 3 } });
});

it("names the license next to a ready model and shows the full terms before a download", async () => {
  await mount();
  await openEasy();
  const summary = (await easyForm()).getByText(/MIT · Apache-2.0/);
  expect(summary.closest("details")!.open).toBe(false);

  cleanup();
  catalog = withoutModel();
  await mount();
  const terms = (await easyForm()).getByText(t("provider_outputs"));
  expect(terms.closest("details")).toBeNull();
});

it("installs the missing engine before the model with one click", async () => {
  catalog = { ...withoutModel(), ace_step_available: false };
  await mount();
  await openEasy();
  const form = await easyForm();
  const download = await form.findByRole<HTMLButtonElement>("button", { name: new RegExp(t("picker_download_use")) });
  await waitFor(() => expect(download.disabled).toBe(false));
  fireEvent.click(download);
  await waitFor(() => expect(calls("use_models")).toHaveLength(1));
  const order = mocks.invoke.mock.calls.map(([name]) => name).filter(name => ["install_engine_package", "use_models"].includes(name));
  expect(order).toEqual(["install_engine_package", "use_models"]);
});

it("does not load the model when the engine fails", async () => {
  catalog = { ...withoutModel(), ace_step_available: false };
  answers.install_engine_package = () => { throw new Error("engine broke"); };
  await mount();
  await openEasy();
  const form = await easyForm();
  const download = await form.findByRole<HTMLButtonElement>("button", { name: new RegExp(t("picker_download_use")) });
  await waitFor(() => expect(download.disabled).toBe(false));
  fireEvent.click(download);
  expect(await form.findByRole("alert")).toBeTruthy();
  expect(calls("use_models")).toHaveLength(0);
});

it("shows license and terms on every finished song", async () => {
  songs = [flashSong()];
  await mount();
  await openEasy();
  const list = within(await screen.findByRole("region", { name: t("easy_songs") }));
  const song = within(await list.findByRole("article"));
  expect(song.getByText(t("song_model_license"))).toBeTruthy();
  fireEvent.click(song.getByRole("button", { name: t("song_usage_terms") }));
  expect(screen.getByRole("dialog", { name: t("song_usage_terms") })).toBeTruthy();
});

it("names the download size of Flash before the license is accepted", async () => {
  catalog = catalogWithFlash();
  const { selection } = catalog.profiles![0];
  answers.bootstrap = () => ({ ...setupFixture, needs_setup: false, recommended_profiles: [standard, selection] });
  await mount();
  await openEasy();
  const form = await easyForm();
  fireEvent.change(form.getByRole("combobox", { name: t("easy_model") }), { target: { value: JSON.stringify(Object.values(selection)) } });
  expect((await form.findByRole("region", { name: t("picker_download") })).textContent).toMatch(/\d GiB/);
});

it("deletes a song only after the icon was confirmed", async () => {
  songs = [flashSong()];
  await mount();
  await openEasy();
  const song = within(await screen.findByRole("article", { name: /Harbour/ }));
  fireEvent.click(song.getByRole("button", { name: t("del") }));
  expect(calls("delete_song")).toHaveLength(0);
  fireEvent.click(song.getByRole("button", { name: t("del_q") }));
  await waitFor(() => expect(calls("delete_song")).toHaveLength(1));
});

it("opens a new installation in Easy after the first setup page", async () => {
  let configured = false;
  catalog = withoutModel();
  answers.bootstrap = () => ({ ...setupFixture, needs_setup: !configured });
  answers.setup_estimate = () => ({ missing_bytes: 0, free_bytes: 1024 ** 4 });
  answers.setup_library = () => { configured = true; return { ok: true }; };
  await mount();
  const start = await screen.findByRole<HTMLButtonElement>("button", { name: t("setup_easy_start") });
  await waitFor(() => expect(start.disabled).toBe(false));
  fireEvent.click(start);
  const form = await easyForm();
  expect(await form.findByRole("button", { name: new RegExp(t("picker_download_use")) })).toBeTruthy();
  expect(screen.queryByRole("navigation", { name: "Workspace" })).toBeNull();
  expect(calls("setup_models")).toHaveLength(0);
});

it("keeps an existing installation in Advanced", async () => {
  await mount();
  await screen.findByRole("navigation", { name: "Workspace" });
  expect(screen.getByRole("button", { name: "Advanced" }).getAttribute("aria-pressed")).toBe("true");
});

it("shows one progress for all files and keeps the model choice locked while it downloads", async () => {
  const handlers = new Map<string, ((event: { payload: unknown }) => void)[]>();
  mocks.listen.mockImplementation(async (name: string, handler: (event: { payload: unknown }) => void) => {
    handlers.set(name, [...handlers.get(name) ?? [], handler]);
    return () => {};
  });
  catalog = withoutModel();
  answers.use_models = () => new Promise(() => {});
  await mount();
  await openEasy();
  const form = await easyForm();
  const download = await form.findByRole<HTMLButtonElement>("button", { name: new RegExp(t("picker_download_use")) });
  await waitFor(() => expect(download.disabled).toBe(false));
  fireEvent.click(download);
  const bar = await form.findByRole<HTMLProgressElement>("progressbar", { name: t("picker_download") });
  act(() => handlers.get("model-download-progress")!.forEach(handler =>
    handler({ payload: { file: "one.gguf", files: 2, phase: "downloading", downloaded: 3 * 1024 ** 2, total: 1024 ** 3, bytes_per_second: 0 } })));
  await waitFor(() => expect(bar.value).toBe(3 * 1024 ** 2));
  expect(form.getByRole<HTMLSelectElement>("combobox", { name: t("easy_model") }).disabled).toBe(true);
});

// @vitest-environment happy-dom
import { catalogFixture, catalogWithFlash, catalogWithMuLaCover, catalogWithNativeProfiles, saved, xl } from "../models/model-fixtures";
import { StrictMode } from "react";
import visionPin from "../../../models/vision-model.json";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { ModelCatalog, Settings } from "../../types";
import type { StemProfile } from "../../stems";
import { modelName } from "../../model-options";
import { setLang, t } from "../../i18n.js";
import { createAppQueryClient } from "../data";
import { EventBridge } from "../events";
import { I18nProvider } from "../i18n";
import { setupFixture, standard } from "../setup/fixtures";
import { SettingsDialog } from "./SettingsDialog";
import type { SettingsPage } from "./SettingsNavigation";

const ipc = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn(), confirm: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: ipc.invoke, convertFileSrc: (path: string) => path }));
vi.mock("@tauri-apps/api/event", () => ({ listen: ipc.listen }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: ipc.confirm }));
const handlers = new Map<string, (event: { payload: unknown }) => void>();
const onClose = vi.fn(), onUse = vi.fn();
let current: Settings, catalog: ModelCatalog;
let huggingFaceConfigured: boolean;
let stemEngineReady: boolean;
beforeEach(() => {
  vi.resetAllMocks(); handlers.clear(); setLang("en");
  ipc.listen.mockImplementation(async (name, handler) => { handlers.set(name, handler); return () => handlers.delete(name); });
  current = saved(); catalog = structuredClone(catalogFixture);
  huggingFaceConfigured = false;
  stemEngineReady = false;
  catalog.hardware.ram_bytes = 64 * 1024 ** 3;
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "get_settings") return { ...current };
    if (name === "model_catalog") return structuredClone(catalog);
    if (name === "discover_hugging_face_models") return { candidates: [], unavailable_repositories: [] };
    if (name === "stem_models") return { engine_ready: stemEngineReady, platform_supported: true, python_required: true, models: [] };
    if (name === "stem_install_engine") { stemEngineReady = true; return; }
    if (name === "engine_package_status") return [];
    if (name === "hugging_face_token_status") return huggingFaceConfigured;
    if (name === "set_hugging_face_token") return huggingFaceConfigured = args.token !== null;
    if (name === "save_settings") { current = { ...current, ...args.values }; return { ...current }; }
    if (name === "download_title_model") { catalog.title_model = { ...catalog.title_model, present: true, verified: true }; return; }
    if (name === "use_models" || name === "select_models") {
      current = { ...current, model_provider: args.selection.provider, synthesis_model: args.selection.synthesis, lm_model: args.selection.language };
      catalog.selection = args.selection;
      return args.selection;
    }
    if (name === "phone_access_status") return { enabled: false, port: 8767, token: "", addresses: [] };
    if (name === "get_mcp_settings") return { enabled: false, port: 0, scope: "local", urls: [], running: false, managed_by_environment: false };
    if (name === "generation_policy") return { recommended_steps: 30 };
  });
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { this.open = false; };
});
afterEach(cleanup);

function mount(strict = false, currentSelection = standard) {
  const client = createAppQueryClient();
  const view = <QueryClientProvider client={client}><I18nProvider><EventBridge>
    <SettingsDialog open layout="auto" build={setupFixture.installed_build} platform="macos" onClose={onClose} onBusyChange={() => {}} onMoveLibrary={() => {}} onLayoutChange={() => {}}
      modelManager={{ selection: standard, currentSelection, selectionRevision: 1, onUse }} />
  </EventBridge></I18nProvider></QueryClientProvider>;
  render(strict ? <StrictMode>{view}</StrictMode> : view);
}
function goTo(page: SettingsPage) { fireEvent.click(screen.getByRole("button", { name: t(`settings_page_${page}`) })); }
function submit() { fireEvent.submit(screen.getByRole("button", { name: t("save") }).closest("form")!); }

async function addModel() {
  fireEvent.click(screen.getByRole("button", { name: t("models_add") }));
  return screen.findByRole("dialog", { name: t("models_add") });
}
function closeCatalog(dialog: HTMLElement) { fireEvent.keyDown(dialog, { key: "Escape" }); }

it("sets and removes a masked Hugging Face token without submitting the settings draft", async () => {
  mount();
  const timeout = await screen.findByRole("spinbutton");
  fireEvent.change(timeout, { target: { value: "75" } });
  const general = screen.getByRole("group", { name: t("settings_app") });
  fireEvent.click(within(general).getByRole("button", { name: t("settings_page_general") }));
  const input = await screen.findByLabelText<HTMLInputElement>(t("hf_token"));
  expect(input.type).toBe("password");
  fireEvent.change(input, { target: { value: "  hf_example-only  " } });
  fireEvent.click(screen.getByRole("button", { name: t("hf_token_save") }));
  await screen.findByText(t("hf_token_saved"));
  expect(ipc.invoke).toHaveBeenCalledWith("set_hugging_face_token", { token: "hf_example-only" });
  expect(input.value).toBe("");
  fireEvent.click(screen.getByRole("button", { name: t("hf_token_remove") }));
  await waitFor(() => expect(screen.queryByText(t("hf_token_saved"))).toBeNull());
  expect(ipc.invoke).toHaveBeenCalledWith("set_hugging_face_token", { token: null });
  expect(ipc.invoke.mock.calls.some(([command]) => command === "save_settings")).toBe(false);
  goTo("generation");
  expect(screen.getByRole<HTMLInputElement>("spinbutton").value).toBe("75");
});

it.each(["models", "llm"] as const)("keeps the local folder path out of the %s inventory", async page => {
  catalog.models_dir = "/Volumes/External/AI Models";
  mount(); await screen.findByRole("spinbutton"); goTo(page);
  await screen.findByRole("table", { name: t(page === "models" ? "models_music" : "models_llm_embeddings") });
  expect(screen.queryAllByText(catalog.models_dir)).toHaveLength(0);
});

it("lists local models first and opens the catalog only from Add model", async () => {
  catalog.models = catalog.models.map(model => ({
    ...model, verified: model.file === standard.synthesis,
    present: model.file === standard.synthesis || model.file === standard.language || model.category === "embedding",
    partial_bytes: 100,
  }));
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  const table = await screen.findByRole("table", { name: t("models_music") });
  expect(screen.queryByRole("table", { name: t("models_llm_embeddings") })).toBeNull();
  expect(within(table).getAllByRole("row")).toHaveLength(2);
  expect(within(table).getByText(modelName(standard.synthesis))).toBeTruthy();
  expect(within(table).queryByText(modelName(standard.language))).toBeNull();
  expect(within(table).queryByText(modelName(xl.synthesis))).toBeNull();
  goTo("llm");
  const generalModels = await screen.findByRole("table", { name: t("models_llm_embeddings") });
  expect(within(generalModels).getAllByRole("row")).toHaveLength(4);
  const languageRow = within(within(generalModels).getByText(modelName(standard.language)).closest("tr")!);
  expect(languageRow.getByText(t("browser_active"))).toBeTruthy();
  expect(languageRow.getByText(t("picker_verify"), { exact: false })).toBeTruthy();
  expect(languageRow.getByRole<HTMLButtonElement>("button", { name: `${t("model_remove")} · ${modelName(standard.language)}` }).disabled).toBe(true);
  expect(within(generalModels).getByText(modelName(catalog.title_model.file))).toBeTruthy();
  expect(within(generalModels).getByText(modelName(catalog.models.find(model => model.category === "embedding")!.file))).toBeTruthy();
  expect(screen.queryByRole("button", { name: t("models_add") })).toBeNull();
  goTo("models");
  expect(screen.queryByRole("searchbox")).toBeNull();
  const add = screen.getByRole("button", { name: t("models_add") }); add.focus();
  const dialog = await addModel();
  expect(within(dialog).getByRole("searchbox")).toBeTruthy();
  expect(screen.getAllByRole("dialog")).toHaveLength(2);
  expect(dialog.closest("form")).toBeNull();
  closeCatalog(dialog);
  await waitFor(() => expect(screen.queryByRole("dialog", { name: t("models_add") })).toBeNull());
  expect(screen.getByRole("dialog", { name: t("settings_title") })).toBeTruthy();
  expect(onClose).not.toHaveBeenCalled(); expect(document.activeElement).toBe(add);
});

it("offers Add model when no local files are installed", async () => {
  catalog.models = catalog.models.map(model => ({ ...model, verified: false, present: false }));
  catalog.title_model = { ...catalog.title_model, verified: false, present: false };
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  expect(await screen.findByText(t("models_installed_empty"))).toBeTruthy();
  expect(screen.queryByRole("table")).toBeNull();
  expect(await addModel()).toBeTruthy();
});

it("switches a model in the extra dialog without saving unrelated settings drafts", async () => {
  mount();
  fireEvent.change(await screen.findByRole("spinbutton"), { target: { value: "75" } });
  goTo("models"); const dialog = await addModel();
  await within(dialog).findByRole("group", { name: t("browser_precision") });
  fireEvent.click(within(dialog).getByRole("button", { name: "XL SFT" }));
  expect(onUse).not.toHaveBeenCalled();
  fireEvent.click(within(dialog).getByRole("button", { name: t("picker_use") }));
  await waitFor(() => expect(onUse).toHaveBeenCalledWith(xl, 1));
  closeCatalog(dialog);
  await waitFor(() => expect((screen.getByRole("button", { name: t("save") }) as HTMLButtonElement).disabled).toBe(false));
  expect(onClose).not.toHaveBeenCalled();
  expect(ipc.invoke.mock.calls.filter(([name]) => name === "save_settings")).toHaveLength(0);
  expect(screen.getAllByRole("dialog")).toHaveLength(1);
  goTo("generation");
  expect((screen.getByRole("spinbutton") as HTMLInputElement).value).toBe("75");
  submit();
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("save_settings", { values: { timeout_minutes: 75 } }));
});

it("activates a verified installed model without starting a download", async () => {
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  const name = await screen.findByText(modelName(xl.synthesis));
  fireEvent.click(within(name.closest("tr")!).getByRole("button", { name: t("picker_use") }));
  await waitFor(() => expect(onUse).toHaveBeenCalledWith(xl, 1));
  expect(ipc.invoke).toHaveBeenCalledWith("select_models", { selection: xl });
  expect(ipc.invoke.mock.calls.some(([command]) => command === "use_models")).toBe(false);
  expect(screen.queryByRole("dialog", { name: t("models_add") })).toBeNull();
});

it("lists each multi-file profile once and only activates complete, verified profiles", async () => {
  catalog = catalogWithNativeProfiles();
  catalog.hardware.ram_bytes = 64 * 1024 ** 3;
  const heartmula = catalog.profiles!.find(profile => profile.selection.synthesis === "heartmula-oss-3b-hny")!;
  const yue = catalog.profiles!.find(profile => profile.selection.provider === "yue2")!;
  heartmula.available = true;
  yue.available = true;
  catalog.models = catalog.models.map(model => ({
    ...model, present: heartmula.files.includes(model.file) || model.file === yue.files[0],
    verified: heartmula.files.includes(model.file) || model.file === yue.files[0],
  }));
  catalog.title_model = { ...catalog.title_model, present: false, verified: false };
  const bundleBytes = catalog.models.filter(model => heartmula.files.includes(model.file)).reduce((sum, model) => sum + model.estimated_bytes, 0);

  mount(); await screen.findByRole("spinbutton"); goTo("models");
  const table = await screen.findByRole("table", { name: t("models_music") });
  expect(within(table).getAllByRole("row")).toHaveLength(3);
  const completeRow = within(table).getByText(heartmula.name).closest("tr")!;
  expect(within(completeRow).getByText(t("picker_installed"), { exact: false })).toBeTruthy();
  expect(within(completeRow).getByText(`${new Intl.NumberFormat("en", { maximumFractionDigits: 1 }).format(bundleBytes / 1024 ** 3)} GiB`)).toBeTruthy();
  const incompleteRow = within(table).getByText(yue.name).closest("tr")!;
  expect(within(incompleteRow).getByText(t("picker_missing"), { exact: false })).toBeTruthy();
  expect(within(incompleteRow).queryByRole("button", { name: t("picker_use") })).toBeNull();
  fireEvent.click(within(completeRow).getByRole("button", { name: t("picker_use") }));
  await waitFor(() => expect(onUse).toHaveBeenCalledWith(heartmula.selection, 1));
});

async function musicRow(name: string) {
  return within((await screen.findByText(name)).closest("tr")!);
}

function installMulacover() {
  catalog = catalogWithMuLaCover();
  const mulacover = catalog.profiles!.find(profile => profile.selection.synthesis === "mulacover-noncommercial")!;
  catalog.models = catalog.models.map(model => mulacover.files.includes(model.file) ? { ...model, present: true, verified: true } : model);
  return mulacover;
}

it("explains why an installed model needs Expert Mode and leads to its switch", async () => {
  const { name } = installMulacover();
  current = { ...current, expert_mode: false };
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  const row = await musicRow(name);
  expect(row.getByText(t("picker_installed"), { exact: false })).toBeTruthy();
  expect(row.queryByRole("button", { name: t("picker_use") })).toBeNull();
  expect(row.getByText(t("expert_mode_locked"))).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: t("expert_settings") }));
  expect(await screen.findByRole("switch", { name: t("expert_mode") })).toBeTruthy();
});

it("offers an installed expert model once Expert Mode is on", async () => {
  const { name, selection } = installMulacover();
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  const row = await musicRow(name);
  expect(row.queryByText(t("expert_mode_locked"))).toBeNull();
  expect(screen.queryByRole("button", { name: t("expert_settings") })).toBeNull();
  fireEvent.click(row.getByRole("button", { name: t("picker_use") }));
  await waitFor(() => expect(onUse).toHaveBeenCalledWith(selection, 1));
});

function installFlash(available: (synthesis: string) => boolean = () => true) {
  catalog = catalogWithFlash(null);
  const eight = catalog.profiles!.filter(({ selection }) => selection.synthesis.endsWith("-8bit"));
  catalog.profiles = catalog.profiles!.map(profile => ({ ...profile, available: profile.available && available(profile.selection.synthesis) }));
  catalog.models = catalog.models.map(model => eight[0].files.includes(model.file) ? { ...model, present: true, verified: true } : model);
  return eight.map(profile => profile.selection);
}

const flashRow = async () => within((await screen.findByText("ACE Music v1 Flash")).closest("tr")!);

it("marks and protects the shared Flash weights whichever engine is active", async () => {
  for (const selection of installFlash()) {
    catalog.selection = selection;
    mount(false, selection); await screen.findByRole("spinbutton"); goTo("models");
    const row = await flashRow();
    expect(row.getByText(t("browser_active"))).toBeTruthy();
    expect(row.queryByRole("button", { name: t("picker_use") })).toBeNull();
    expect(row.getByRole<HTMLButtonElement>("button", { name: `${t("model_remove")} · ACE Music v1 Flash · MLX 8-bit` }).disabled).toBe(true);
    cleanup();
  }
});

it.each([["official", 0, () => true], ["native", 1, (synthesis: string) => synthesis.includes("native")]] as const)(
  "uses the %s engine for installed Flash weights", async (_, engine, available) => {
    const selection = installFlash(available)[engine];
    mount(); await screen.findByRole("spinbutton"); goTo("models");
    fireEvent.click((await flashRow()).getByRole("button", { name: t("picker_use") }));
    await waitFor(() => expect(onUse).toHaveBeenCalledWith(selection, 1));
  });

it("names only the files that shared Flash leftovers consist of", async () => {
  installFlash();
  const own = (file: string) => file.includes("/lm-mlx-8bit/");
  catalog.models = catalog.models.map(model => own(model.file) ? { ...model, present: false, verified: false } : model);
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  const files = (await screen.findByText("ACE Music v1 Flash")).title.split("\n");
  expect(files.sort()).toEqual(catalog.profiles!.find(({ selection }) => selection.synthesis.endsWith("mlx-8bit"))!.files.filter(file => !own(file)).sort());
});

it("protects active model files and removes a multi-file model only after confirmation", async () => {
  catalog = catalogWithNativeProfiles();
  const heartmula = catalog.profiles![0];
  catalog.models = catalog.models.map(model => heartmula.files.includes(model.file) ? { ...model, present: true } : model);
  const original = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation((name, args) => {
    if (name === "remove_model") {
      catalog.models = catalog.models.map(model => heartmula.files.includes(model.file) ? { ...model, present: false } : model);
      return Promise.resolve();
    }
    return original(name, args);
  });
  ipc.confirm.mockResolvedValueOnce(false).mockResolvedValueOnce(true);

  mount(); await screen.findByRole("spinbutton"); goTo("models");
  const removeName = (name: string) => `${t("model_remove")} · ${name}`;
  const active = await screen.findByRole<HTMLButtonElement>("button", { name: removeName(modelName(standard.synthesis)) });
  expect(active.disabled).toBe(true);
  const heartmulaRemoval = removeName(`${heartmula.name} · F32`);
  const remove = screen.getByRole<HTMLButtonElement>("button", { name: heartmulaRemoval });
  fireEvent.click(remove);
  await waitFor(() => expect(ipc.confirm).toHaveBeenCalledTimes(1));
  await waitFor(() => expect(remove.disabled).toBe(false));
  expect(ipc.invoke.mock.calls.some(([name]) => name === "remove_model")).toBe(false);
  fireEvent.click(remove);
  await waitFor(() => expect(screen.queryByRole("button", { name: heartmulaRemoval })).toBeNull());
  expect(ipc.invoke).toHaveBeenCalledWith("remove_model", { target: { kind: "profile", selection: heartmula.selection } });
});

/** A copied HeartMuLa profile whose checksum proof does not match the new files. */
function copyHeartmula() {
  catalog = catalogWithNativeProfiles();
  const heartmula = catalog.profiles![0];
  catalog.models = catalog.models.map(model => heartmula.files.includes(model.file) ? { ...model, present: true, verified: false } : model);
  return { heartmula, name: `${t("model_verify")} · ${heartmula.name} · F32` };
}

function onVerify(verify: () => Promise<void>) {
  const original = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation((name, args) => name === "verify_installed_model" ? verify() : original(name, args));
}

it("verifies copied profiles and single files without changing the selection", async () => {
  const { heartmula, name } = copyHeartmula();
  const single = catalog.models.find(model => model.file === xl.synthesis)!;
  single.verified = false;
  onVerify(async () => {
    const { target } = ipc.invoke.mock.calls.at(-1)![1];
    const files = target.kind === "file" ? [target.file] : heartmula.files;
    catalog.models = catalog.models.map(model => files.includes(model.file) ? { ...model, verified: true } : model);
  });
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  for (const [label, target] of [
    [name, { kind: "profile", selection: heartmula.selection }],
    [`${t("model_verify")} · ${modelName(xl.synthesis)}`, { kind: "file", file: xl.synthesis }],
  ] as const) {
    const button = await screen.findByRole<HTMLButtonElement>("button", { name: label });
    await waitFor(() => expect(button.disabled).toBe(false));
    fireEvent.click(button);
    await waitFor(() => expect(screen.queryByRole("button", { name: label })).toBeNull());
    expect(ipc.invoke).toHaveBeenCalledWith("verify_installed_model", { target });
  }
  expect(onUse).not.toHaveBeenCalled();
  expect(ipc.invoke.mock.calls.some(([command]) => ["use_models", "select_models"].includes(command))).toBe(false);
});

it("offers no check for verified or incomplete models", async () => {
  const { heartmula } = copyHeartmula();
  catalog.models.find(model => model.file === heartmula.files[0])!.present = false;
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  expect(await screen.findByText(heartmula.name)).toBeTruthy();
  expect(screen.queryByText(t("model_verify"))).toBeNull();
});

it("names damaged files until the next action and keeps the model in the list", async () => {
  const { heartmula, name } = copyHeartmula();
  let finish!: () => void;
  onVerify(() => Promise.reject(new Error(`model_verify_damaged:${heartmula.files[0]}`)));
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  const button = await screen.findByRole<HTMLButtonElement>("button", { name });
  fireEvent.click(button);
  const alert = await screen.findByRole("alert");
  expect(alert.textContent).toBe(t("model_verify_damaged", heartmula.files[0]));
  expect(alert.textContent).toContain(heartmula.files[0]);
  await waitFor(() => expect(button.disabled).toBe(false));
  onVerify(() => new Promise(resolve => { finish = resolve; }));
  fireEvent.click(button);
  await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
  finish();
});

it("shows the progress of a check and cancels it without an error", async () => {
  const { name } = copyHeartmula();
  let fail!: (error: Error) => void;
  onVerify(() => new Promise((_, reject) => { fail = reject; }));
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  fireEvent.click(await screen.findByRole("button", { name }));
  const cancel = await screen.findByRole("button", { name: t("provider_cancel_verification") });
  const add = screen.getByRole<HTMLButtonElement>("button", { name: t("models_add") });
  expect(add.disabled).toBe(true);
  expect(screen.getByRole("progressbar", { name: t("model_verify") })).toBeTruthy();
  act(() => handlers.get("model-download-progress")!({ payload: { file: "weights.gguf", phase: "verifying", downloaded: 1, total: 2, bytes_per_second: 0 } }));
  expect(await screen.findByText(/weights.gguf/)).toBeTruthy();
  fireEvent.click(cancel);
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("cancel_model_download", { scope: "models", key: "verify" }));
  fail(new Error("Operation cancelled"));
  await waitFor(() => expect(screen.queryByRole("progressbar")).toBeNull());
  expect(add.disabled).toBe(false);
  expect(screen.queryByRole("alert")).toBeNull();
  expect(screen.getByRole("button", { name })).toBeTruthy();
});

it("keeps downloads visible and cancellable after closing the extra dialog", async () => {
  catalog.models = catalog.models.map(model => ({ ...model, verified: false, present: false }));
  let fail!: (error: Error) => void;
  const original = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation((name, args) => {
    if (name === "use_models") return new Promise((_, reject) => { fail = reject; });
    if (name === "cancel_model_download") {
      handlers.get("model-download-progress")!({ payload: null });
      fail(new Error("Operation cancelled"));
      return Promise.resolve();
    }
    return original(name, args);
  });
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  const dialog = await addModel();
  await within(dialog).findByRole("group", { name: t("browser_precision") });
  fireEvent.click(within(dialog).getByRole("button", { name: "XL SFT" }));
  fireEvent.click(within(dialog).getByRole("button", { name: t("picker_download_use") }));
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("use_models", { selection: xl }));
  act(() => handlers.get("model-download-progress")!({ payload: { file: "weights.gguf", phase: "downloading", downloaded: 1, total: 2, bytes_per_second: 0 } }));
  closeCatalog(dialog);
  expect(await screen.findByText(/weights.gguf/)).toBeTruthy();
  expect((screen.getByRole("progressbar", { name: t("picker_download") }) as HTMLProgressElement).value).toBe(1);
  goTo("generation");
  expect((screen.getByRole("button", { name: t("save") }) as HTMLButtonElement).disabled).toBe(true);
  submit(); expect(onClose).not.toHaveBeenCalled();
  goTo("models");
  fireEvent.click(screen.getByRole("button", { name: t("picker_cancel_download") }));
  await waitFor(() => expect(screen.queryByRole("progressbar")).toBeNull());
  expect(onUse).not.toHaveBeenCalled(); expect(current.synthesis_model).toBe(standard.synthesis);
});

it("applies Expert Mode separately before opening the catalog and retains other draft edits", async () => {
  current.expert_mode = false; catalog.expert_mode = false;
  mount();
  fireEvent.change(await screen.findByRole("spinbutton"), { target: { value: "75" } });
  goTo("general");
  fireEvent.click(screen.getByRole("switch", { name: t("expert_mode") }));
  fireEvent.click(screen.getByRole("button", { name: t("settings_apply_expert") }));
  await waitFor(() => expect(screen.queryByRole("button", { name: t("settings_apply_expert") })).toBeNull());
  goTo("models");
  const dialog = await addModel();
  expect(await within(dialog).findByRole("switch", { name: t("picker_compatible") })).toBeTruthy();
  expect(ipc.invoke.mock.calls.filter(([name]) => name === "save_settings")).toEqual([["save_settings", { values: { expert_mode: true } }]]);
  closeCatalog(dialog); expect(onClose).not.toHaveBeenCalled();
  goTo("generation"); expect((screen.getByRole("spinbutton") as HTMLInputElement).value).toBe("75");
});

it("retains failed Expert Mode edits for retry", async () => {
  current.expert_mode = false; catalog.expert_mode = false;
  const original = ipc.invoke.getMockImplementation()!; let failing = true;
  ipc.invoke.mockImplementation((name, args) => name === "save_settings" && failing ? Promise.reject(new Error("Disk full")) : original(name, args));
  mount(); await screen.findByRole("spinbutton"); goTo("general");
  fireEvent.click(screen.getByRole("switch", { name: t("expert_mode") }));
  fireEvent.click(screen.getByRole("button", { name: t("settings_apply_expert") }));
  expect(await screen.findByText(/Disk full/)).toBeTruthy();
  expect((screen.getByRole("switch", { name: t("expert_mode") }) as HTMLInputElement).checked).toBe(true);
  expect(current.expert_mode).toBe(false);
  failing = false;
  fireEvent.click(screen.getByRole("button", { name: t("settings_apply_expert") }));
  await waitFor(() => expect(screen.queryByRole("button", { name: t("settings_apply_expert") })).toBeNull());
  goTo("models");
  const dialog = await addModel();
  expect(await within(dialog).findByRole("switch", { name: t("picker_compatible") })).toBeTruthy();
});

it("downloads the title model from LLM and refreshes that inventory", async () => {
  catalog.title_model.verified = false; catalog.title_model.present = false;
  mount(); await screen.findByRole("spinbutton"); goTo("llm");
  fireEvent.click(await screen.findByRole("button", { name: t("title_model_download") }));
  expect(await screen.findByText(modelName(catalog.title_model.file))).toBeTruthy();
  expect(onUse).not.toHaveBeenCalled(); expect(onClose).not.toHaveBeenCalled();
});

it("handles native cancel in the extra dialog without closing Settings", async () => {
  mount(); await screen.findByRole("spinbutton"); goTo("models");
  const dialog = await addModel();
  const event = new Event("cancel", { bubbles: true, cancelable: true }); fireEvent(dialog, event);
  expect(event.defaultPrevented).toBe(true); expect(onClose).not.toHaveBeenCalled();
  expect(screen.queryByRole("dialog", { name: t("models_add") })).toBeNull();
  expect(screen.getByRole("dialog", { name: t("settings_title") })).toBeTruthy();
});

it("keeps the add dialog open when Strict Mode delivers a queued native close event from effect cleanup", async () => {
  const close = vi.spyOn(HTMLDialogElement.prototype, "close").mockImplementation(function (this: HTMLDialogElement) {
    this.open = false;
    setTimeout(() => this.dispatchEvent(new Event("close")), 0);
  });
  try {
    mount(true); await screen.findByRole("spinbutton"); goTo("models");
    const dialog = await addModel();
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
    expect(screen.getByRole("dialog", { name: t("models_add") })).toBe(dialog);
    expect((dialog as HTMLDialogElement).open).toBe(true);
    expect(onClose).not.toHaveBeenCalled();
    (dialog as HTMLDialogElement).close();
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
    expect(screen.queryByRole("dialog", { name: t("models_add") })).toBeNull();
    expect(screen.getByRole("dialog", { name: t("settings_title") })).toBeTruthy();
  } finally { cleanup(); close.mockRestore(); }
});

it("groups the model pages in order and opens the separation catalog from Add model", async () => {
  mount();
  const group = await screen.findByRole("group", { name: t("settings_models_group") });
  expect(within(group).getAllByRole("button").map(button => button.textContent)).toEqual(
    ["engines", "models", "llm", "stems"].map(page => t(`settings_page_${page}`)),
  );
  expect(ipc.invoke.mock.calls.some(([name]) => name === "stem_models")).toBe(false);
  goTo("models");
  expect(screen.queryByRole("searchbox")).toBeNull();
  expect(screen.queryByRole("button", { name: t("hf_token") })).toBeNull();
  goTo("stems");
  expect(screen.getByRole("heading", { name: t("settings_page_stems") })).toBeTruthy();
  expect(screen.queryByLabelText(t("hf_token"))).toBeNull();
  expect(await screen.findByText(t("models_installed_empty"))).toBeTruthy();
  expect(screen.queryByRole("searchbox")).toBeNull();
  const add = screen.getByRole("button", { name: t("models_add") });
  add.focus();
  const dialog = await addModel();
  expect(dialog.closest("form")).toBeNull();
  expect(within(dialog).getByRole("searchbox", { name: t("stem_search_hf") })).toBeTruthy();
  closeCatalog(dialog);
  await waitFor(() => expect(dialog.isConnected).toBe(false));
  expect(document.activeElement).toBe(add);
  expect(onClose).not.toHaveBeenCalled();
  expect(ipc.invoke.mock.calls.some(([name]) => name === "save_settings")).toBe(false);
});

it("opens Engines from the stem catalog and installs Demucs in the engine table", async () => {
  const original = ipc.invoke.getMockImplementation()!;
  let rejectInstall: ((reason: string) => void) | undefined;
  let hold = true;
  ipc.invoke.mockImplementation((name, args) => {
    if (name === "stem_install_engine" && hold) return new Promise((_, reject) => { rejectInstall = reject; });
    if (name === "stem_pause_transfer") {
      hold = false;
      rejectInstall?.("Operation cancelled");
      return Promise.resolve();
    }
    return original(name, args);
  });
  mount(); await screen.findByRole("spinbutton"); goTo("stems");
  const stemPage = within(screen.getByRole("region", { name: t("settings_page_stems") }));
  expect(await stemPage.findByText(t("stem_engine_missing"))).toBeTruthy();
  const installName = `${t("engine_install")} · ${t("stem_engine")}`;
  expect(stemPage.queryByRole("button", { name: installName })).toBeNull();
  const catalog = within(await addModel());
  fireEvent.click(catalog.getByRole("button", { name: t("settings_page_engines") }));
  expect(screen.queryByRole("dialog", { name: t("models_add") })).toBeNull();
  const table = within(await screen.findByRole("table", { name: t("settings_page_engines") }));
  fireEvent.click(table.getByRole("button", { name: installName }));
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("stem_install_engine"));
  act(() => handlers.get("engine-download-progress")!({
    payload: { file: "pytorch.zip", phase: "downloading", downloaded: 128, total: 256, bytes_per_second: 0 },
  }));
  await waitFor(() => expect(screen.getByRole<HTMLProgressElement>("progressbar", { name: t("picker_download") }).value).toBe(128));
  const progress = screen.getByRole("progressbar", { name: t("picker_download") }).parentElement!;
  fireEvent.click(within(progress).getByRole("button", { name: t("cancel") }));
  expect(await screen.findByText(t("engine_cancelled"))).toBeTruthy();
  expect(ipc.invoke).toHaveBeenCalledWith("stem_pause_transfer", { id: "engine" });
  fireEvent.click(table.getByRole("button", { name: installName }));
  expect(await table.findByText(t("picker_installed"))).toBeTruthy();
  goTo("stems");
  expect(screen.queryByText(t("stem_engine_missing"))).toBeNull();
  expect(onClose).not.toHaveBeenCalled();
});

it.each([
  ["stem_engine_probe_timeout", "Der Probelauf der Demucs-Laufzeit hat zu lange gedauert."],
  ["stem_engine_install_timeout", "Ein Schritt der Demucs-Installation hat zu lange gedauert."],
  ["stem_python_missing", "starte die App neu"],
])("shows the Demucs installation error %s in Engines", async (key, expected) => {
  setLang("de");
  const original = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation((name, args) => name === "stem_install_engine"
    ? Promise.reject(key)
    : original(name, args));
  mount();
  await screen.findByRole("spinbutton");
  goTo("engines");
  fireEvent.click(await screen.findByRole("button", { name: `${t("engine_install")} · ${t("stem_engine")}` }));

  expect((await screen.findByRole("alert")).textContent).toContain(expected);
  expect(screen.queryByText(t("stem_engine_timeout"))).toBeNull();
});

it("lists installed stem revisions and keeps a catalog download visible after closing it", async () => {
  const artifact = { file: "weights.safetensors", bytes: 1024 ** 2, sha256: "a".repeat(64) };
  const pin = { model: "htdemucs", repository: "adefossez/HTDemucs", revision: "1".repeat(40) };
  const existing = { ...pin, artifact };
  const profile: StemProfile = {
    id: pin.model, name: "HTDemucs", author: "Meta", repository: pin.repository, revision: pin.revision,
    roles: ["vocals", "drums"], architecture: "HTDemucs", engine: "Demucs", engine_version: "4.0.1",
    code_license: "MIT", weights_license: "", artifact, configuration: { ...artifact, file: "model.yaml", bytes: 32 },
    error: null, installed: [existing], active: existing, pending: null, status: "ready", downloaded: 0,
  };
  const available: StemProfile = {
    ...profile, id: "htdemucs-6s", name: "HTDemucs 6s", repository: "adefossez/HTDemucs-6s",
    installed: [], active: null, status: "available",
  };
  const next = { model: available.id, repository: available.repository, revision: available.revision };
  const original = ipc.invoke.getMockImplementation()!;
  let finish!: () => void;
  ipc.invoke.mockImplementation((name, args) => {
    if (name === "stem_models") return Promise.resolve({ engine_ready: true, platform_supported: true, models: structuredClone([profile, available]) });
    if (name === "stem_check_update") return Promise.resolve({ pin, revision: pin.revision, artifact });
    if (name === "stem_install_model") return new Promise<void>(resolve => {
      available.status = "installing";
      available.pending = { ...next, artifact };
      handlers.get("stem-models-changed")?.({ payload: null });
      finish = () => {
        available.active = { ...next, artifact };
        available.installed = [available.active];
        available.pending = null;
        available.status = "ready";
        handlers.get("stem-models-changed")?.({ payload: null });
        resolve();
      };
    });
    return original(name, args);
  });
  mount(); await screen.findByRole("spinbutton"); goTo("stems");
  const inventory = within(await screen.findByRole("table", { name: t("settings_page_stems") }));
  expect(inventory.getByText(t("browser_active"))).toBeTruthy();
  expect(inventory.queryByText("HTDemucs 6s")).toBeNull();
  fireEvent.click(inventory.getByRole("button", { name: t("stem_check_update") }));
  expect(await inventory.findByText(t("stem_up_to_date"))).toBeTruthy();
  const dialog = await addModel();
  const install = within(dialog).getByRole<HTMLButtonElement>("button", { name: t("stem_install") });
  await waitFor(() => expect(install.disabled).toBe(false));
  fireEvent.click(install);
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("stem_install_model", { pin: next }));
  await screen.findByRole("button", { name: t("stem_pause") });
  act(() => handlers.get("stem-download-progress")!({
    payload: { file: artifact.file, phase: "downloading", downloaded: 128, total: artifact.bytes, bytes_per_second: 0 },
  }));
  closeCatalog(dialog);
  expect(screen.getByRole<HTMLProgressElement>("progressbar", { name: t("picker_download") }).value).toBe(128);
  expect(screen.getByRole("button", { name: t("stem_pause") })).toBeTruthy();
  cleanup();
  mount(); await screen.findByRole("spinbutton"); goTo("stems");
  const pause = await screen.findByRole("button", { name: t("stem_pause") });
  expect(screen.queryByRole("button", { name: t("stem_discard") })).toBeNull();
  fireEvent.click(pause);
  expect(ipc.invoke).toHaveBeenCalledWith("stem_pause_transfer", { id: next.model });
  await act(async () => finish());
  expect(await within(screen.getByRole("table", { name: t("settings_page_stems") })).findByText("HTDemucs 6s")).toBeTruthy();
  expect(screen.queryByRole("progressbar", { name: t("picker_download") })).toBeNull();
  expect(onClose).not.toHaveBeenCalled();
});

function separationProfile(): StemProfile {
  const artifact = { file: "weights.safetensors", bytes: 1024 ** 2, sha256: "a".repeat(64) };
  return {
    id: "htdemucs", name: "HTDemucs", author: "Meta", repository: "adefossez/HTDemucs", revision: "1".repeat(40),
    roles: ["vocals", "drums"], architecture: "HTDemucs", engine: "Demucs", engine_version: "4.0.1",
    code_license: "MIT", weights_license: "", artifact, configuration: { ...artifact, file: "model.yaml", bytes: 32 },
    error: null, installed: [], active: null, pending: null, status: "available", downloaded: 0,
  };
}

it("offers both Demucs downloads, keeps Mega 53 gated and explains the native settings", async () => {
  const profile = separationProfile();
  const original = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation((name, args) => name === "stem_models"
    ? Promise.resolve({ engine_ready: true, platform_supported: true, accelerator: "mps", native_available: true, pytorch_available: false,
      models: [profile, { ...profile, id: "htdemucs-6s", name: "HTDemucs 6s" },
        { ...profile, id: "mvsep-mega-53", name: "Mega 53", engine: "bs-roformer", status: "engine_missing_status" }] })
    : original(name, args));
  mount(); await screen.findByRole("spinbutton"); goTo("stems");
  await screen.findByText(t("stem_native_standard_only"));
  expect(screen.queryByRole("combobox", { name: t("stem_default_engine") })).toBeNull();
  const dialog = await addModel();
  expect(within(dialog).getAllByRole("button", { name: t("stem_install") })).toHaveLength(2);
  const mega = within(dialog).getByText("Mega 53").closest("article")!;
  expect(within(mega).queryByRole("button", { name: t("stem_install") })).toBeNull();
  expect(within(mega).getByRole("button", { name: /PyTorch/ })).toBeTruthy();
});

it("labels separation models with the inference device reported by the runtime", async () => {
  const profile = separationProfile();
  const original = ipc.invoke.getMockImplementation()!;
  let accelerator = "mps";
  ipc.invoke.mockImplementation((name, args) => name === "stem_models"
    ? Promise.resolve({ engine_ready: true, platform_supported: true, python_required: false, accelerator, models: [profile] })
    : original(name, args));
  mount(); await screen.findByRole("spinbutton"); goTo("stems");
  await screen.findByText(t("models_installed_empty"));
  let dialog = await addModel();
  expect(await within(dialog).findByText(new RegExp(` · ${t("stem_gpu_metal")} · `))).toBeTruthy();
  expect(within(dialog).queryByText(new RegExp(` · ${t("stem_cpu")} · `))).toBeNull();
  cleanup();
  accelerator = "cpu";
  mount(); await screen.findByRole("spinbutton"); goTo("stems");
  await screen.findByText(t("models_installed_empty"));
  dialog = await addModel();
  expect(await within(dialog).findByText(new RegExp(` · ${t("stem_cpu")} · `))).toBeTruthy();
});

function visionFixture() {
  const files = [visionPin.model, visionPin.projector];
  const size = files.reduce((total, file) => total + file.estimated_bytes, 0);
  return {
    enabled: false, verified: false, runtime_available: true, files,
    present: false, estimated_bytes: size, download_bytes: size, local_bytes: 0,
  };
}

it("installs, disables, enables and removes the optional vision pair without changing the music profile", async () => {
  const model = catalog.vision_model = visionFixture();
  const size = model.estimated_bytes;
  const original = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "download_vision_model") return Object.assign(model, { enabled: true, present: true, verified: true, download_bytes: 0, local_bytes: size });
    if (name === "disable_vision_model") return Object.assign(model, { enabled: false });
    if (name === "remove_model") return Object.assign(model, { enabled: false, present: false, verified: false, download_bytes: size, local_bytes: 0 });
    return original(name, args);
  });
  ipc.confirm.mockResolvedValue(true);
  mount(); await screen.findByRole("spinbutton"); goTo("llm");
  const button = (name: string) => screen.findByRole<HTMLButtonElement>("button", { name });
  const install = await button("Install and enable");
  expect(ipc.invoke.mock.calls.some(([name]) => name === "download_vision_model")).toBe(false);
  fireEvent.click(install);
  const disable = await button("Disable image analysis");
  expect(ipc.invoke.mock.calls.filter(([name]) => name === "download_vision_model")).toHaveLength(1);
  const table = screen.getByRole("table", { name: t("models_llm_embeddings") });
  expect(within(table).getAllByText(/Qwen3-VL 2B/)).toHaveLength(1);
  await waitFor(() => expect(disable.disabled).toBe(false));
  fireEvent.click(disable);
  const enable = await button("Enable image analysis");
  await waitFor(() => expect(enable.disabled).toBe(false));
  fireEvent.click(enable);
  await button("Disable image analysis");
  const remove = await button(`${t("model_remove")} · Qwen3-VL 2B`);
  await waitFor(() => expect(remove.disabled).toBe(false));
  fireEvent.click(remove);
  await button("Install and enable");
  expect(ipc.invoke).toHaveBeenCalledWith("remove_model", { target: { kind: "vision" } });
  expect(onUse).not.toHaveBeenCalled();
});

it("shows only the scene download's progress and cancels that transfer by key", async () => {
  catalog.vision_model = visionFixture();
  let abort!: (reason: Error) => void;
  const original = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation((name, args) => {
    if (name === "download_vision_model") return new Promise((_, reject) => { abort = reject; });
    if (name === "cancel_model_download") {
      abort(new Error("Operation cancelled"));
      return Promise.resolve();
    }
    return original(name, args);
  });
  mount(); await screen.findByRole("spinbutton"); goTo("llm");
  fireEvent.click(await screen.findByRole("button", { name: t("vision_install") }));
  const cancel = await screen.findByRole("button", { name: t("picker_cancel_download") });
  const payload = { file: "vision.gguf", phase: "downloading", downloaded: 22, total: 40, bytes_per_second: 0 };
  act(() => handlers.get("vision-download-progress")!({ payload }));
  act(() => handlers.get("model-download-progress")!({ payload: { ...payload, file: "music.gguf" } }));
  expect(await screen.findByText(/vision\.gguf/)).toBeTruthy();
  fireEvent.click(cancel);
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("cancel_model_download", { scope: "models", key: "vision" }));
  await screen.findByRole("button", { name: t("vision_install") });
  expect(screen.queryByRole("alert")).toBeNull();
});

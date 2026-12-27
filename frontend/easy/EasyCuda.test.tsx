// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { setLang, t } from "../i18n.js";
import { profile } from "../model-options";
import { createAppQueryClient } from "../react/data";
import { EventBridge } from "../react/events";
import { I18nProvider } from "../react/i18n";
import { catalogFixture, catalogWithHeartMuLa } from "../react/models/model-fixtures";
import { standard } from "../react/setup/fixtures";
import type { CudaStatus, ModelCatalog, ModelSelection } from "../types";
import { EasyModelPicker } from "./EasyModelPicker";
import { useEasyModel } from "./useEasyModel";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));

const GIB = 1024 ** 3, ENGINE_BYTES = GIB;
const windows = { ...catalogFixture.hardware, platform: "windows", gpu: "NVIDIA GeForce RTX 4070", nvidia_card: true, cpu_only: false, cuda: { minimum_compute_capability: "7.5", architecture_supported: true } };
const status = (state: CudaStatus["state"], details: string | null = null): CudaStatus => ({ state, download_bytes: 384 * 1024 ** 2, details });
const steps = ["install_engine_package", "install_cuda_runtime", "use_models"];

let catalog: ModelCatalog;
let answers: Record<string, (args?: Record<string, unknown>) => unknown>;
let handlers: Map<string, (event: { payload: unknown }) => void>;

function modelInstalled(installed: boolean) {
  catalog = { ...catalog, ace_step_available: installed, models: catalog.models.map(model => ({ ...model, verified: installed, present: installed })) };
}

beforeEach(() => {
  vi.resetAllMocks();
  setLang("en");
  handlers = new Map();
  catalog = { ...catalogFixture, hardware: windows, free_bytes: 100 * GIB };
  modelInstalled(false);
  mocks.listen.mockImplementation(async (name, handler) => { handlers.set(name, handler); return () => {}; });
  answers = {
    model_catalog: () => catalog,
    engine_package_status: () => [{ id: "ace-step", bytes: ENGINE_BYTES }],
    cuda_status: () => status("runtime_missing"),
    install_cuda_runtime: () => status("ready"),
    use_models: () => { modelInstalled(true); return standard; },
  };
  mocks.invoke.mockImplementation(async (name: string, args) => answers[name]?.(args));
});
afterEach(() => { cleanup(); localStorage.clear(); });

function Easy({ selection }: { selection: ModelSelection }) {
  return <EasyModelPicker state={useEasyModel(true, [selection])} disabled={false} />;
}
const mount = (selection = standard) => render(<QueryClientProvider client={createAppQueryClient()}>
  <I18nProvider><EventBridge><Easy selection={selection} /></EventBridge></I18nProvider>
</QueryClientProvider>);

/** The engine package and the missing files of the standard model. */
const requiredBytes = () => ENGINE_BYTES + profile(catalog, standard).download;
const calls = (...names: string[]) => mocks.invoke.mock.calls.map(([name]) => name).filter(name => names.includes(name));
const emit = (name: string, payload: unknown) => act(() => handlers.get(name)!({ payload }));
const included = () => screen.queryByText(new RegExp(t("easy_cuda_included")));
const offer = () => screen.queryByText(t("easy_cuda_offer"));
const button = (name: string) => screen.findByRole<HTMLButtonElement>("button", { name: new RegExp(t(name)) });

async function download() {
  const start = await button("picker_download_use");
  await waitFor(() => expect(start.disabled).toBe(false));
  return start;
}
/** Keep the CUDA installation open until the test settles it. */
function holdCuda() {
  let settle!: { resolve: (value: CudaStatus) => void; reject: (reason: unknown) => void };
  answers.install_cuda_runtime = () => new Promise<CudaStatus>((resolve, reject) => { settle = { resolve, reject }; });
  return () => settle;
}

it("loads engine, CUDA and model in this order and names the size of CUDA before", async () => {
  mount();
  await waitFor(() => expect(included()?.textContent).toContain("384 MiB"));
  const start = await download();
  expect(start.textContent).toContain(new Intl.NumberFormat("en", { maximumFractionDigits: 1 }).format((requiredBytes() + status("ready").download_bytes) / GIB));
  fireEvent.click(start);
  await waitFor(() => expect(calls("use_models")).toHaveLength(1));
  expect(calls(...steps)).toEqual(steps);
  await waitFor(() => expect(screen.queryByRole("region", { name: t("picker_download") })).toBeNull());
  expect(offer()).toBeNull();
});

it("shows CUDA as its own step with progress and installation", async () => {
  const cuda = holdCuda();
  mount();
  await waitFor(() => expect(included()).toBeTruthy());
  fireEvent.click(await download());
  await screen.findByText(t("easy_step_cuda"));
  emit("cuda-progress", { file: "cublas.zip", files: 1, phase: "downloading", downloaded: 100, total: 400, bytes_per_second: 0 });
  await waitFor(() => expect(screen.getByRole<HTMLProgressElement>("progressbar").value).toBe(100));
  emit("cuda-stage", "installing");
  await screen.findByText(t("cuda_installing"));
  expect(calls("use_models")).toHaveLength(0);
  await act(async () => cuda().resolve(status("ready")));
  await waitFor(() => expect(calls("use_models")).toHaveLength(1));
});

it("continues with the model when CUDA fails and offers it again afterwards", async () => {
  answers.install_cuda_runtime = () => { throw new Error("Checksum mismatch"); };
  mount();
  await waitFor(() => expect(included()).toBeTruthy());
  fireEvent.click(await download());
  await waitFor(() => expect(offer()).toBeTruthy());
  expect(calls("use_models")).toHaveLength(1);
  expect(screen.queryByRole("alert")).toBeNull();
});

it("skips only CUDA and still loads the model", async () => {
  const cuda = holdCuda();
  answers.cancel_model_download = () => cuda().reject("Operation cancelled");
  mount();
  await waitFor(() => expect(included()).toBeTruthy());
  fireEvent.click(await download());
  fireEvent.click(await button("easy_cuda_skip"));
  await waitFor(() => expect(calls("use_models")).toHaveLength(1));
  expect(mocks.invoke.mock.calls.filter(([name]) => name === "cancel_model_download")).toEqual([["cancel_model_download", { scope: "engines", key: "cuda" }]]);
});

it("keeps cancelling everything in the engine step", async () => {
  let reject!: (reason: unknown) => void;
  answers.install_engine_package = () => new Promise((_, fail) => { reject = fail; });
  answers.cancel_model_download = () => reject("Operation cancelled");
  mount();
  await waitFor(() => expect(included()).toBeTruthy());
  fireEvent.click(await download());
  fireEvent.click(await button("picker_cancel_download"));
  await screen.findByText(t("engine_cancelled"));
  expect(calls("install_cuda_runtime", "use_models")).toEqual([]);
});

it("leaves CUDA out when only engine and model fit on the drive", async () => {
  // Enough for the CUDA archives, but not for the unpacked files beside them.
  catalog = { ...catalog, free_bytes: requiredBytes() + 512 * 1024 ** 2 + 500 * 1024 ** 2 };
  mount();
  const start = await download();
  await waitFor(() => expect(calls("cuda_status")).toHaveLength(1));
  await act(async () => {});
  expect(included()).toBeNull();
  fireEvent.click(start);
  await waitFor(() => expect(calls("use_models")).toHaveLength(1));
  expect(calls("install_cuda_runtime")).toEqual([]);
});

it.each([
  ["never answers", () => new Promise(() => {})],
  ["fails", () => { throw new Error("broken"); }],
  ["cannot finish", () => status("check_failed")],
])("downloads without CUDA while the check %s", async (_, check) => {
  answers.cuda_status = check;
  mount();
  fireEvent.click(await download());
  await waitFor(() => expect(calls("use_models")).toHaveLength(1));
  expect(calls("install_cuda_runtime")).toEqual([]);
  expect(offer()).toBeNull();
});

it.each([
  ["macOS", { platform: "macos" }],
  ["Linux", { platform: "linux" }],
  ["another card", { gpu: "AMD Radeon RX 7800", nvidia_card: false }],
  ["an unsupported architecture", { cuda: { minimum_compute_capability: "7.5", architecture_supported: false } }],
])("neither checks nor offers CUDA on %s", async (_, hardware) => {
  modelInstalled(true);
  catalog = { ...catalog, hardware: { ...windows, ...hardware } };
  mount();
  await screen.findByRole("combobox");
  await act(async () => {});
  expect(calls("cuda_status")).toEqual([]);
  expect(offer()).toBeNull();
});

it.each(["ready", "driver_missing", "driver_error", "cuda_failed", "unsupported_build", "check_failed"] as const)("offers nothing for a ready model with %s", async state => {
  modelInstalled(true);
  answers.cuda_status = () => status(state);
  mount();
  await waitFor(() => expect(calls("cuda_status")).toHaveLength(1));
  await act(async () => {});
  expect(offer()).toBeNull();
});

it("does not offer CUDA for models of other engines", async () => {
  const heartmula = catalogWithHeartMuLa();
  const { selection } = heartmula.profiles![0];
  catalog = { ...heartmula, hardware: windows, models: heartmula.models.map(model => ({ ...model, verified: true, present: true })),
    profiles: heartmula.profiles!.map(profile => ({ ...profile, available: true })) };
  mount(selection);
  expect((await screen.findByRole("combobox")).textContent).toContain("HeartMuLa");
  await act(async () => {});
  expect(calls("cuda_status")).toEqual([]);
  expect(offer()).toBeNull();
});

it("adds the runtime to a ready model and can be cancelled and retried", async () => {
  modelInstalled(true);
  const cuda = holdCuda();
  answers.cancel_model_download = () => cuda().reject("Operation cancelled");
  mount();
  fireEvent.click(await button("cuda_download"));
  await screen.findByText(t("easy_step_cuda"));
  emit("cuda-progress", { file: "cublas.zip", files: 1, phase: "downloading", downloaded: 100, total: 400, bytes_per_second: 0 });
  await waitFor(() => expect(screen.getByRole<HTMLProgressElement>("progressbar").value).toBe(100));
  expect(screen.getByRole<HTMLSelectElement>("combobox").disabled).toBe(false);
  fireEvent.click(await button("picker_cancel_download"));
  await screen.findByText(t("cuda_cancelled"));

  fireEvent.click(await button("cuda_download"));
  await waitFor(() => expect(calls("install_cuda_runtime")).toHaveLength(2));
  await act(async () => cuda().resolve(status("ready")));
  await waitFor(() => expect(screen.queryByRole("progressbar")).toBeNull());
  expect(offer()).toBeNull();
  expect(calls("use_models")).toEqual([]);
});

it("explains a failed installation and an installation without effect", async () => {
  modelInstalled(true);
  answers.install_cuda_runtime = () => { throw new Error("Not enough free disk space"); };
  mount();
  fireEvent.click(await button("cuda_download"));
  expect((await screen.findByRole("alert")).textContent).toBe(t("cuda_download_failed"));
  expect(screen.getByText(/Not enough free disk space/)).toBeTruthy();

  answers.install_cuda_runtime = () => status("cuda_failed", "CUDA device could not be initialized");
  fireEvent.click(await button("cuda_download"));
  await waitFor(() => expect(screen.getByRole("alert").textContent).toBe(t("cuda_start_failed")));
  expect(offer()).toBeNull();
});

it("stays hidden after it was dismissed", async () => {
  modelInstalled(true);
  mount();
  fireEvent.click(await button("easy_cuda_hide"));
  expect(offer()).toBeNull();
  cleanup();
  mocks.invoke.mockClear();
  mount();
  await waitFor(() => expect(calls("cuda_status")).toHaveLength(1));
  await act(async () => {});
  expect(offer()).toBeNull();
});

// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../../i18n.js";
import type { Bootstrap, CudaStatus, GenerationPolicy } from "../../types";
import { createAppQueryClient } from "../data";
import { I18nProvider } from "../i18n";
import { setupFixture } from "./fixtures";
import { SetupScreen } from "./SetupScreen";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path }));

const MISSING = /keinen NVIDIA-Treiber gefunden/, START_FAILED = /Treiber ist installiert, aber CUDA startet nicht/;
const withoutDriver: Bootstrap["hardware"] = {
  ...setupFixture.hardware, platform: "windows", gpu: "NVIDIA GeForce RTX 4060", nvidia_card: true, cpu_only: false, nvidia: null,
  cuda: { minimum_compute_capability: "7.5", architecture_supported: null },
};
const withDriver: Bootstrap["hardware"] = { ...withoutDriver, nvidia: { compute_capability: "8.9", driver_version: "571.96" } };
/** Without a driver, the usable card gives the name. */
const besideIntel: Bootstrap["hardware"] = { ...withoutDriver, gpu: "Intel(R) UHD Graphics 770" };
const cuda = (state: CudaStatus["state"]): CudaStatus => ({ state, details: null, download_bytes: 402682743 });
/** What the backend reports on a fresh installation, before ACE-Step is installed. */
const freshPolicy: Partial<GenerationPolicy> = { backend: "unknown", detected_backend: "unknown", available: false };

let checkCuda: () => Promise<CudaStatus>;
let loadPolicy: () => Promise<Partial<GenerationPolicy>>;
beforeEach(() => {
  vi.resetAllMocks();
  setLang("de");
  loadPolicy = async () => freshPolicy;
  mocks.invoke.mockImplementation(async (name: string) => {
    if (name === "cuda_status") return checkCuda();
    if (name === "generation_policy") return loadPolicy();
    if (name === "setup_estimate") return { missing_bytes: 0, free_bytes: 1e12 };
    if (name === "setup_library") return { ok: true, mode: "single", backend_status: null };
  });
});
afterEach(cleanup);

function mount(hardware = withDriver) {
  const complete = vi.fn(), ready = vi.fn();
  render(<QueryClientProvider client={createAppQueryClient()}><I18nProvider><SetupScreen bootstrap={{ ...setupFixture, hardware }} onComplete={complete} onReady={ready} /></I18nProvider></QueryClientProvider>);
  return { complete, ready };
}

/** Answers the next CUDA checks by hand. */
function holdCheck() {
  let finish!: (status: CudaStatus) => void;
  checkCuda = () => new Promise(resolve => { finish = resolve; });
  return (state: CudaStatus["state"]) => finish(cuda(state));
}

const start = () => screen.getByRole("button", { name: "Los geht’s" });
const recheck = () => screen.getByRole("button", { name: "Erneut prüfen" });
const expectNoHint = () => expect(document.querySelector("#cudaSetup")).toBeNull();
const calls = (name: string) => mocks.invoke.mock.calls.filter(([command]) => command === name).length;

it.each([
  ["driver_missing", withoutDriver, MISSING, "NVIDIA-Treiber herunterladen"],
  ["driver_missing", besideIntel, MISSING, "NVIDIA-Treiber herunterladen"],
  ["driver_missing", withDriver, START_FAILED, "NVIDIA-Treiberseite öffnen"],
  ["driver_error", withDriver, START_FAILED, "NVIDIA-Treiberseite öffnen"],
] as const)("shows the hint for %s and still starts Easy", async (state, hardware, text, button) => {
  checkCuda = async () => cuda(state);
  const { complete } = mount(hardware);
  expect(await screen.findByText(text)).toBeVisible();
  expect(screen.getByRole("button", { name: button })).toBeVisible();
  expect(start()).toBeEnabled();
  fireEvent.click(start());
  await waitFor(() => expect(complete).toHaveBeenCalledWith("easy"));
});

it.each(["ready", "runtime_missing", "check_failed", "unsupported_gpu", "unsupported_build", "cuda_failed"] as const)("stays silent for %s on a fresh installation", async state => {
  checkCuda = async () => cuda(state);
  const { ready } = mount();
  await waitFor(() => expect(ready).toHaveBeenCalledOnce());
  expectNoHint();
  expect(start()).toBeEnabled();
});

it.each([
  ["on a Mac", setupFixture.hardware],
  ["without an NVIDIA card", { ...besideIntel, nvidia_card: false }],
])("does not check CUDA %s", async (_name, hardware) => {
  const { ready } = mount(hardware);
  await waitFor(() => expect(ready).toHaveBeenCalledOnce());
  expect(calls("cuda_status")).toBe(0);
  expectNoHint();
});

it("neither announces nor waits for the first check", async () => {
  holdCheck();
  const { complete } = mount();
  await waitFor(() => expect(calls("cuda_status")).toBe(1));
  await waitFor(() => expect(start()).toBeEnabled());
  expectNoHint();
  fireEvent.click(start());
  await waitFor(() => expect(complete).toHaveBeenCalledWith("easy"));
});

it("does not blame the driver before it is known whether ACE-Step is installed", async () => {
  let finishPolicy!: (policy: Partial<GenerationPolicy>) => void;
  loadPolicy = () => new Promise(resolve => { finishPolicy = resolve; });
  checkCuda = async () => cuda("cuda_failed");
  const { ready } = mount();
  await waitFor(() => expect(start()).toBeEnabled());
  expectNoHint();
  finishPolicy(freshPolicy);
  await waitFor(() => expect(ready).toHaveBeenCalledOnce());
  expectNoHint();
});

it("keeps the hint, the focus and the start button while checking again, then removes a solved problem", async () => {
  checkCuda = async () => cuda("driver_error");
  mount();
  const hint = await screen.findByText(START_FAILED);
  await waitFor(() => expect(start()).toBeEnabled());
  const button = recheck(), estimates = calls("setup_estimate");
  for (const state of ["driver_error", "runtime_missing"] as const) {
    const finish = holdCheck(), checks = calls("cuda_status");
    button.focus();
    fireEvent.click(button);
    fireEvent.click(button);
    await waitFor(() => expect(calls("cuda_status")).toBe(checks + 1));
    await waitFor(() => expect(button).toHaveAttribute("aria-disabled", "true"));
    expect(hint).toBeVisible();
    expect(button).toBeEnabled();
    expect(button).toHaveFocus();
    expect(start()).toBeEnabled();
    expect(screen.queryByText(/wird geprüft/)).toBeNull();
    finish(state);
    if (state === "driver_error") {
      await waitFor(() => expect(button).toHaveAttribute("aria-disabled", "false"));
      expect(hint).toBeVisible();
      expect(button).toHaveFocus();
    }
  }
  await waitFor(expectNoHint);
  expect(calls("setup_estimate")).toBe(estimates);
});

it("starts Easy while a new check is still running", async () => {
  checkCuda = async () => cuda("driver_error");
  const { complete } = mount();
  await screen.findByText(START_FAILED);
  await waitFor(() => expect(start()).toBeEnabled());
  holdCheck();
  fireEvent.click(recheck());
  await waitFor(() => expect(calls("cuda_status")).toBe(2));
  fireEvent.click(start());
  await waitFor(() => expect(complete).toHaveBeenCalledWith("easy"));
});

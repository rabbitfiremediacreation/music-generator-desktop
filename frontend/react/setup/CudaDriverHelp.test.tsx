// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../../i18n.js";
import type { Bootstrap, CudaStatus, GenerationPolicy } from "../../types";
import { createAppQueryClient } from "../data";
import { I18nProvider } from "../i18n";
import { measuredBackend, setupFixture } from "./fixtures";
import { SetupScreen } from "./SetupScreen";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), openUrl: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: mocks.openUrl }));

const DOWNLOAD = "NVIDIA-Treiber herunterladen", DRIVER_PAGE = "NVIDIA-Treiberseite öffnen";
const VULKAN = /hat Vulkan als Rechengerät erkannt/, FALLBACK = /mit Vulkan oder auf der CPU laufen/;
const RESTART = /Treiber ist installiert, aber CUDA startet nicht.*den Rechner neu/;
const withoutDriver: Bootstrap["hardware"] = {
  ...setupFixture.hardware, platform: "windows", gpu: "NVIDIA GeForce RTX 4060", nvidia_card: true, cpu_only: false, nvidia: null,
  cuda: { minimum_compute_capability: "7.5", architecture_supported: null },
};
const withDriver: Bootstrap["hardware"] = { ...withoutDriver, nvidia: { compute_capability: "8.9", driver_version: "571.96" } };

let status: CudaStatus;
let policy: Partial<GenerationPolicy>;
beforeEach(() => {
  vi.resetAllMocks();
  setLang("de");
  policy = { backend: "gpu", detected_backend: "vulkan", available: true };
  mocks.openUrl.mockResolvedValue(undefined);
  mocks.invoke.mockImplementation(async (name: string) => {
    if (name === "cuda_status") return status;
    if (name === "setup_estimate") return { missing_bytes: 0, free_bytes: 1e12 };
    if (name === "generation_policy") return policy;
    if (name === "setup_models") return { ok: true, mode: "single", backend_status: measuredBackend };
  });
});
afterEach(cleanup);

/** Open the model step after the CUDA check returned the given result. */
async function showHint(state: CudaStatus["state"], details: string | null, hardware = withDriver, client = createAppQueryClient()) {
  status = { state, details, download_bytes: 402682743 };
  const view = render(<QueryClientProvider client={client}><I18nProvider><SetupScreen bootstrap={{ ...setupFixture, hardware }} onComplete={() => {}} /></I18nProvider></QueryClientProvider>);
  await next();
  await screen.findByText("Erneut prüfen");
  return view;
}

async function next() {
  const button = await screen.findByRole("button", { name: /^(Weiter|Erweiterte Einrichtung)$/ });
  await waitFor(() => expect(button).toBeEnabled());
  fireEvent.click(button);
}

const diagnostics = () => screen.getByText("Technische Diagnose").parentElement!;

it("asks for a driver download only when no driver was found", async () => {
  await showHint("driver_missing", "LoadLibraryExW failed", withoutDriver);
  expect(await screen.findByText(/keinen NVIDIA-Treiber gefunden/)).toBeVisible();
  expect(screen.queryByText(RESTART)).toBeNull();
  expect(screen.queryByRole("button", { name: DRIVER_PAGE })).toBeNull();
  expect(diagnostics()).toHaveTextContent("LoadLibraryExW failed Treiber: Unbekannt Grafikkarte: NVIDIA GeForce RTX 4060");
  fireEvent.click(screen.getByRole("button", { name: DOWNLOAD }));
  expect(mocks.openUrl).toHaveBeenCalledWith("https://www.nvidia.com/Download/index.aspx");
});

it.each([
  ["driver_error", "cuInit: 999"],
  ["driver_missing", "LoadLibraryExW failed"],
  ["cuda_failed", "CUDA device could not be initialized"],
] as const)("names the installed driver and suggests a restart for %s (%s)", async (state, reason) => {
  await showHint(state, reason);
  expect(await screen.findByText(RESTART)).toBeVisible();
  expect(screen.getByText("Installierte Treiberversion: 571.96")).toBeVisible();
  expect(screen.getByText(VULKAN)).toBeVisible();
  expect(screen.queryByRole("button", { name: DOWNLOAD })).toBeNull();
  expect(diagnostics()).not.toHaveAttribute("open");
  expect(diagnostics()).toHaveTextContent(`${reason} Treiber: 571.96 Grafikkarte: NVIDIA GeForce RTX 4060`);
  fireEvent.click(screen.getByRole("button", { name: DRIVER_PAGE }));
  expect(mocks.openUrl).toHaveBeenCalledWith("https://www.nvidia.com/Download/index.aspx");
});

it("recognizes a loaded driver without a known version", async () => {
  await showHint("driver_error", "cuInit: 100", withoutDriver);
  expect(await screen.findByText(RESTART)).toBeVisible();
  expect(screen.queryByText(/Installierte Treiberversion/)).toBeNull();
  expect(diagnostics()).toHaveTextContent("cuInit: 100 Treiber: Unbekannt");
});

it("keeps the reason when the driver page cannot be opened", async () => {
  mocks.openUrl.mockRejectedValue("No browser");
  await showHint("driver_error", "cuInit: 999");
  fireEvent.click(await screen.findByRole("button", { name: DRIVER_PAGE }));
  await waitFor(() => expect(diagnostics()).toHaveTextContent("No browser cuInit: 999"));
});

it.each([
  ["vulkan", VULKAN, FALLBACK],
  ["unknown", FALLBACK, VULKAN],
  ["cpu", /geht für die Klangerzeugung von der CPU aus/, FALLBACK],
] as const)("states only what the %s detection supports", async (detected, shown, hidden) => {
  policy = { backend: detected === "vulkan" ? "gpu" : detected, detected_backend: detected, available: true };
  await showHint("driver_error", "cuInit: 999");
  expect(await screen.findByText(shown)).toBeVisible();
  expect(screen.queryByText(hidden)).toBeNull();
});

it("does not blame the driver while ACE-Step is not installed and checks again after setup", async () => {
  policy = { backend: "unknown", detected_backend: "unknown", available: false };
  const client = createAppQueryClient();
  const view = await showHint("cuda_failed", "LoadLibraryExW failed", withDriver, client);
  expect(await screen.findByText(/erst prüfen, wenn ACE-Step installiert ist/)).toBeVisible();
  expect(screen.queryByText(RESTART)).toBeNull();
  expect(screen.queryByRole("button", { name: /NVIDIA-Treiber/ })).toBeNull();
  await next();
  policy = { backend: "gpu", detected_backend: "cuda", available: true };
  fireEvent.click(await screen.findByRole("button", { name: "Modelle laden und testen" }));
  await screen.findByRole("button", { name: "Zum Studio" });
  view.unmount();
  await showHint("ready", null, withDriver, client);
  expect(await screen.findByText(/CUDA ist verfügbar/)).toBeVisible();
});

it("offers only the CUDA components when they are missing", async () => {
  await showHint("runtime_missing", "cudart64_13.dll: LoadLibraryExW failed");
  expect(await screen.findByRole("button", { name: "CUDA-Unterstützung herunterladen" })).toBeVisible();
  expect(screen.queryByRole("button", { name: /NVIDIA-Treiber/ })).toBeNull();
  expect(screen.queryByText(RESTART)).toBeNull();
});

it("shows neither a driver hint nor diagnostics when CUDA is ready", async () => {
  await showHint("ready", null);
  expect(await screen.findByText(/CUDA ist verfügbar/)).toBeVisible();
  expect(screen.queryByRole("button", { name: /NVIDIA-Treiber/ })).toBeNull();
  expect(screen.queryByText("Technische Diagnose")).toBeNull();
});

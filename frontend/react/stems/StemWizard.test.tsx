// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { setLang, t } from "../../i18n.js";
import "../i18n";
import { StemWizard } from "./StemWizard";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));

afterEach(cleanup);

it("allows source selection but requires the runtime before separation", async () => {
  setLang("en");
  invoke.mockReset();
  invoke.mockImplementation(async (name: string) => {
    if (name === "stem_models") return { engine_ready: false, platform_supported: true, models: [] };
    if (name === "stem_pick_sources") return [{ name: "Take.wav", source: {
      id: "take", name: "Take.wav", audio: { rate: 48000, frames: 48000, channels: 1, peaks: [0.5] },
    } }];
    if (name === "stem_source_audio") return "take.wav";
    if (name === "list_folders") return { folders: [] };
  });
  const onOpenEngines = vi.fn();
  render(<QueryClientProvider client={new QueryClient()}>
    <StemWizard onQueued={vi.fn()} onPreview={vi.fn()} onOpenEngines={onOpenEngines} onOpenModels={vi.fn()} />
  </QueryClientProvider>);
  fireEvent.click(await screen.findByRole("button", { name: t("stem_import") }));
  await screen.findByText("Take.wav");
  fireEvent.change(screen.getByLabelText(t("stem_range_start")), { target: { value: "0.25" } });
  expect(screen.getByRole<HTMLButtonElement>("button", { name: t("stem_continue") }).disabled).toBe(true);
  fireEvent.click(await screen.findByRole("button", { name: t("settings_page_engines") }));
  expect(onOpenEngines).toHaveBeenCalledOnce();
  expect(invoke).not.toHaveBeenCalledWith("stem_install_engine");
});

it("opens model settings when no installed model is ready", async () => {
  setLang("en");
  invoke.mockReset();
  invoke.mockImplementation(async (name: string) => {
    if (name === "stem_models") return { engine_ready: true, platform_supported: true, models: [{ status: "available" }] };
    if (name === "list_folders") return { folders: [] };
  });
  const onOpenModels = vi.fn();
  render(<QueryClientProvider client={new QueryClient()}>
    <StemWizard onQueued={vi.fn()} onPreview={vi.fn()} onOpenEngines={vi.fn()} onOpenModels={onOpenModels} />
  </QueryClientProvider>);
  fireEvent.click(await screen.findByRole("button", { name: t("settings_page_stems") }));
  expect(onOpenModels).toHaveBeenCalledOnce();
  expect(screen.queryByRole("button", { name: t("stem_install") })).toBeNull();
});

it.each(["mps", "cuda"])("queues the confirmed revision and roles after switching engines on %s", async accelerator => {
  setLang("en");
  const pin = { model: "htdemucs", repository: "adefossez/HTDemucs", revision: "1".repeat(40) };
  const artifact = { file: "model.safetensors", sha256: "f".repeat(64), bytes: 1024 };
  const profile = {
    id: "htdemucs", name: "HTDemucs", engine: "demucs", author: "Meta", repository: pin.repository, revision: pin.revision,
    roles: ["drums", "bass", "other", "vocals"], active: { ...pin, artifact }, installed: [],
    status: "ready", artifact, configuration: { ...artifact, file: "model.yaml" }, downloaded: 0,
  };
  const sources = ["First.wav", "Second.wav"].map((name, index) => ({
    id: `source-${index}`, song_id: null, name, hash: "b".repeat(64),
    audio: { rate: 48000, frames: 48000, channels: 2, peaks: [] },
  }));
  invoke.mockImplementation(async (command: string, args) => {
    switch (command) {
      case "stem_models": return { accelerator, engine_ready: true, platform_supported: true, native_available: true, preferred_engine: accelerator === "cuda" ? "pytorch" : "audio_cpp",
        models: [profile, { ...profile, id: "htdemucs-6s", name: "HTDemucs 6s", roles: [...profile.roles, "guitar", "piano"], active: { ...pin, model: "htdemucs-6s" } }] };
      case "stem_pick_sources": return sources.map(source => ({ name: source.name, source, error: null }));
      case "stem_source_audio": return "source.wav";
      case "stem_preflight": return { frames: 44100, bytes: 4 * 1024 ** 2, seconds: 1 };
      case "stem_start": return `job-${args.request.source_id}`;
      case "stem_job": return { id: args.id, status: "done", phase: "done" };
      case "list_folders": return { folders: [{ id: "demo", name: "Demos", count: 0 }] };
    }
  });
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const onQueued = vi.fn();
  render(<QueryClientProvider client={client}>
    <StemWizard onQueued={onQueued} onPreview={vi.fn()} onOpenEngines={vi.fn()} onOpenModels={vi.fn()} />
  </QueryClientProvider>);
  fireEvent.click(await screen.findByRole("button", { name: t("stem_import") }));
  await screen.findByText("First.wav");
  await screen.findByText("Second.wav");
  fireEvent.change(screen.getAllByLabelText(t("stem_range_start"))[0], { target: { value: "0.25" } });
  fireEvent.click(screen.getByRole("button", { name: t("stem_continue") }));
  expect(screen.getByText(t("stem_goal"), { selector: "li" }).getAttribute("aria-current")).toBe("step");
  const model = screen.getByRole("combobox", { name: t("stem_model") });
  const engine = screen.getByRole<HTMLSelectElement>("combobox", { name: t("stem_separation_engine") });
  if (accelerator === "cuda") {
    expect(engine.value).toBe("pytorch");
    expect(screen.getByRole("option", { name: "audio.cpp (CPU)" })).toBeTruthy();
    fireEvent.change(engine, { target: { value: "audio_cpp" } });
    expect(screen.getByText(t("stem_native_cpu_hint"))).toBeTruthy();
  } else {
    expect(screen.getByRole("option", { name: "audio.cpp (Metal)" })).toBeTruthy();
  }
  expect(engine.value).toBe("audio_cpp");
  expect(screen.queryByText(t("stem_advanced"))).toBeNull();
  fireEvent.change(engine, { target: { value: "pytorch" } });
  fireEvent.change(model, { target: { value: "htdemucs-6s" } });
  for (const role of [...profile.roles, "guitar", "piano", "residual"]) {
    expect(screen.getByLabelText<HTMLInputElement>(t(`stem_role_${role}`)).checked).toBe(true);
  }
  expect(screen.getByRole("option", { name: "Instrument and remaining accompaniment" })).toBeTruthy();
  fireEvent.change(screen.getByLabelText(t("stem_goal")), { target: { value: "stem_pair" } });
  fireEvent.change(screen.getByLabelText(t("stem_track")), { target: { value: "piano" } });
  expect(screen.getByLabelText<HTMLInputElement>("Without Piano").checked).toBe(true);
  fireEvent.change(model, { target: { value: profile.id } });
  screen.getByText(t("stem_advanced"), { selector: "summary" }).closest("details")!.open = true;
  fireEvent.change(screen.getByLabelText(t("stem_shifts")), { target: { value: "3" } });
  fireEvent.change(screen.getByLabelText(t("stem_segment")), { target: { value: "5.5" } });
  fireEvent.change(screen.getByLabelText(t("stem_goal")), { target: { value: "vocal_pair" } });
  expect(screen.getByText(t("stem_derived"))).toBeTruthy();
  expect(within(screen.getByRole("group", { name: t("stem_roles") })).getByRole("switch", { name: t("stem_role_vocals") })).toBeTruthy();
  expect(screen.queryByRole("checkbox", { name: t("stem_role_piano") })).toBeNull();
  const preview = screen.getByText(t("stem_preview"), { selector: "summary" }).closest("details")!;
  preview.open = true;
  expect(within(preview).getByLabelText<HTMLInputElement>(t("stem_preview_position")).value).toBe("0.25");
  fireEvent.click(within(preview).getByRole("button", { name: t("stem_preview") }));
  await within(preview).findByRole("button", { name: t("stem_preview_result") });
  expect(invoke).toHaveBeenCalledWith("stem_start", {
    request: expect.objectContaining({ source_id: sources[0].id, start: 0.25, end: 1, preview: true, shifts: 3, segment: 5.5, outputs: ["vocals", "instrumental", "residual"] }),
  });
  fireEvent.click(screen.getByLabelText(t("stem_role_residual")));
  fireEvent.click(screen.getByRole("button", { name: t("stem_continue") }));
  fireEvent.change(screen.getByLabelText(t("stem_project_folder")), { target: { value: "demo" } });
  expect(await screen.findByText("8 MiB")).toBeTruthy();
  expect(screen.queryByRole("button", { name: t("stem_continue") })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: t("stem_start") }));
  await waitFor(() => expect(onQueued).toHaveBeenCalledWith(["job-source-0", "job-source-1"]));
  const enqueued = invoke.mock.calls.filter(([command, args]) => command === "stem_start" && !args.request.preview);
  expect(enqueued.map(([, { request }]) => request)).toEqual(sources.map(source => expect.objectContaining({
    source_id: source.id, pin: expect.objectContaining(pin), outputs: ["vocals", "instrumental"], preview: false, folder_id: "demo",
    shifts: 3, segment: 5.5, engine: "pytorch",
  })));
});

it("selects Mega 53 aggregate or detail tracks and queues the edited selection", async () => {
  setLang("de");
  invoke.mockReset();
  const pin = { model: "mvsep-mega-53", repository: "ZFTurbo/Music-Source-Separation-Training", revision: "v1.0.21" };
  const source = { id: "source", song_id: null, name: "Pulse.wav", hash: "b".repeat(64),
    audio: { rate: 48000, channels: 2, frames: 96000, peaks: [] } };
  invoke.mockImplementation(async (command: string) => {
    if (command === "stem_models") return { engine_ready: true, platform_supported: true, accelerator: "mps", models: [{
      id: pin.model, name: "MVSep Mega 53", engine: "bs-roformer", engine_version: "1",
      roles: ["vocal", "lead-vocal", "back-vocal", "drums", "kick", "saxophone"], status: "ready", active: pin,
    }] };
    if (command === "list_folders") return { folders: [] };
    if (command === "stem_source_audio") return "source.wav";
    if (command === "stem_preflight") return { frames: 88200, bytes: 1000, seconds: 2 };
    if (command === "stem_start") return "queued";
  });
  render(<QueryClientProvider client={new QueryClient()}>
    <StemWizard initialSource={source} onQueued={vi.fn()} onPreview={vi.fn()} onOpenEngines={vi.fn()} onOpenModels={vi.fn()} />
  </QueryClientProvider>);
  await screen.findByText(source.name);
  await waitFor(() => expect(screen.getByRole<HTMLButtonElement>("button", { name: t("stem_continue") }).disabled).toBe(false));
  fireEvent.click(screen.getByRole("button", { name: t("stem_continue") }));
  const tracks = within(screen.getByRole("group", { name: t("stem_roles") }));
  const expectChecked = (...names: string[]) => {
    expect(tracks.queryAllByRole("switch", { checked: true })).toHaveLength(names.length);
    for (const name of names) expect(tracks.getByRole("switch", { name, checked: true })).toBeTruthy();
  };
  const vocal = "Gesang (gesamt) · Summenspur";
  const drums = "Schlagzeug · Summenspur";
  const residual = "Rekonstruktionsdifferenz · Immer aktiv";
  expect(tracks.getByRole<HTMLInputElement>("switch", { name: residual, checked: true }).disabled).toBe(true);
  fireEvent.click(screen.getByRole("button", { name: t("stem_select_all") }));
  expectChecked(vocal, "Leadgesang", "Hintergrundgesang", drums, "Kick", "Saxofon", residual);
  fireEvent.click(screen.getByRole("button", { name: t("stem_select_none") }));
  expectChecked(residual);
  expect(screen.getByRole<HTMLButtonElement>("button", { name: t("stem_continue") }).disabled).toBe(true);
  fireEvent.click(screen.getByRole("button", { name: "Alles ohne Summenspuren" }));
  expectChecked("Leadgesang", "Hintergrundgesang", "Kick", "Saxofon", residual);
  fireEvent.click(screen.getByRole("button", { name: "Nur Summenspuren" }));
  expectChecked(vocal, drums, residual);
  fireEvent.click(screen.getByRole("switch", { name: "Saxofon" }));
  fireEvent.change(screen.getByLabelText(t("stem_backend")), { target: { value: "mps" } });
  expect(screen.queryByText(t("stem_advanced"), { selector: "summary" })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: t("stem_continue") }));
  fireEvent.click(screen.getByRole("button", { name: t("stem_start") }));
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("stem_start", {
    request: expect.objectContaining({ pin, outputs: ["vocal", "drums", "saxophone", "residual"], backend: "mps", overlap: .5, preview: false }),
  }));
});

it.each(["cpu", "mps"])("offers only standard separation on %s without PyTorch, even with a stale preference", async accelerator => {
  setLang("en");
  invoke.mockReset();
  const pin = { model: "htdemucs", repository: "adefossez/HTDemucs", revision: "1".repeat(40) };
  invoke.mockImplementation(async (name: string) => {
    if (name === "stem_models") return {
      accelerator, cuda_available: accelerator === "cpu", engine_ready: true, platform_supported: true, native_available: true, pytorch_available: false, preferred_engine: "pytorch",
      models: [{ id: pin.model, name: "HTDemucs", engine: "demucs", status: "ready", active: pin, roles: ["drums", "bass", "other", "vocals"] }],
    };
    if (name === "stem_pick_sources") return [{ name: "Test.wav", source: {
      id: "take", name: "Test.wav", audio: { rate: 48000, frames: 48000, channels: 1, peaks: [0.5] },
    } }];
    if (name === "stem_source_audio") return "test.wav";
    if (name === "list_folders") return { folders: [] };
    if (name === "stem_start") return "preview";
    if (name === "stem_job") return { id: "preview", status: "done", phase: "done" };
  });
  const onOpenEngines = vi.fn();
  render(<QueryClientProvider client={new QueryClient()}>
    <StemWizard onQueued={vi.fn()} onPreview={vi.fn()} onOpenEngines={onOpenEngines} onOpenModels={vi.fn()} />
  </QueryClientProvider>);
  fireEvent.click(await screen.findByRole("button", { name: t("stem_import") }));
  await screen.findByText("Test.wav");
  fireEvent.click(screen.getByRole("button", { name: t("stem_continue") }));
  expect(screen.queryByRole("option", { name: "PyTorch" })).toBeNull();
  expect(screen.queryByText(t("stem_advanced"))).toBeNull();
  expect(screen.getByText(t("stem_native_standard_only"))).toBeTruthy();
  if (accelerator === "cpu") {
    expect(screen.getByText(t("stem_native_cpu_hint"))).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /PyTorch.*NVIDIA CUDA/ }));
    expect(onOpenEngines).toHaveBeenCalledOnce();
    expect(screen.queryByText(/Metal/)).toBeNull();
  } else {
    expect(screen.queryByText(t("stem_native_cpu_hint"))).toBeNull();
  }
  const preview = screen.getByText(t("stem_preview"), { selector: "summary" }).closest("details")!;
  preview.open = true;
  fireEvent.click(within(preview).getByRole("button", { name: t("stem_preview") }));
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("stem_start", {
    request: expect.objectContaining({ engine: "audio_cpp", quality: "standard", overlap: 0.25, preview: true }),
  }));
});

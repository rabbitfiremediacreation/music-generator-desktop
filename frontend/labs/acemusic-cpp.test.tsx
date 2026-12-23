// @vitest-environment happy-dom
import { QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { I18N, setLang } from "../i18n.js";
import { createAppQueryClient } from "../react/data";
import { I18nProvider } from "../react/i18n";
import { songErrorKey } from "../song-errors";
import { AcemusicCppDialog } from "./AcemusicCppDialog";
import type { LabsStatus, Quantization } from "./api";
import { LabsEngineSettings } from "./LabsEngineSettings";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), openUrl: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: mocks.openUrl }));

const selection = (quantization: Quantization) => ({ provider: "ace-music-flash", synthesis: `ace-music-flash-acemusic-cpp-${quantization}`, language: "" });
const ready = (quantization: Quantization): LabsStatus => ({
  selection: selection(quantization), engine_revision: "c0ffee", unavailable_reason: null, models_ready: true,
  total_bytes: 6 * 1024 ** 3, missing_bytes: 0, free_bytes: 100 * 1024 ** 3, max_seconds: 600,
});
const missing = (quantization: Quantization): LabsStatus => ({ ...ready(quantization), models_ready: false, missing_bytes: 6 * 1024 ** 3 });
let status: (quantization: Quantization) => LabsStatus | null;
let download: () => Promise<void>;
const calls = (name: string) => mocks.invoke.mock.calls.filter(([command]) => command === name);

beforeEach(() => {
  setLang("de");
  status = ready;
  download = async () => {};
  mocks.openUrl.mockReset().mockResolvedValue(undefined);
  mocks.invoke.mockReset().mockImplementation(async (name: string, args: { quantization: Quantization }) => {
    if (name === "labs_acemusic_cpp_status") return status(args.quantization);
    if (name === "labs_acemusic_cpp_report") return null;
    if (name === "labs_acemusic_cpp_download") return download();
    if (name === "get_settings") return { labs_acemusic_cpp: true };
    if (name === "generate") return { ids: ["song"] };
  });
});
afterEach(cleanup);

function show(content: React.ReactNode) {
  render(<QueryClientProvider client={createAppQueryClient()}><I18nProvider>{content}</I18nProvider></QueryClientProvider>);
}
const dialog = () => show(<AcemusicCppDialog onClose={() => {}} />);
const button = (name: string) => screen.findByRole("button", { name, hidden: true });
const field = (name: string) => document.querySelector<HTMLInputElement>(`[name="${name}"]`)!;
const enter = (name: string, value: string) => fireEvent.change(field(name), { target: { value } });
const settings = () => show(<LabsEngineSettings engine="labs_acemusic_cpp" variant={{ quantization: "Q8_0" }} Dialog={AcemusicCppDialog} enabled onChange={() => {}} />);

it("has its own switch, which other builds do not show", async () => {
  settings();
  expect(await screen.findByRole("switch", { name: "ACE Music v1 Flash mit acemusic.cpp" })).toBeTruthy();
  expect(screen.getByText("HIGHLY EXPERIMENTAL")).toBeTruthy();
  cleanup();
  mocks.invoke.mockClear();
  status = () => null;
  settings();
  await waitFor(() => expect(calls("labs_acemusic_cpp_status")).toHaveLength(1));
  await act(async () => {});
  expect(screen.queryByRole("switch")).toBeNull();
});

it("names origin, original and license of the adapted weights before the download", async () => {
  status = missing;
  dialog();
  expect(await screen.findByText(/angepassten Gewichte müssen noch geladen werden: 6 GiB/)).toBeTruthy();
  expect(screen.getByText(/ACE Music hat diese Dateien weder veröffentlicht noch geprüft/)).toBeTruthy();
  expect(screen.getByText("Angepasste Gewichte")).toBeTruthy();
  expect(screen.getByText("GGUF Q8_0")).toBeTruthy();
  expect(screen.getByText(/py3langid/)).toBeTruthy();
  const link = (name: string) => screen.getByRole("link", { name, hidden: true }).getAttribute("href");
  expect(link("ACE Music")).toBe("https://acemusic.ai");
  expect(link("Serveurperso/ACE-Music-V1-Flash-GGUF")).toMatch(/\/tree\/[0-9a-f]{40}$/);
  expect(link("ACE Music v1 Flash Community License")).toMatch(/\/LICENSE$/);
  expect(document.body.textContent).not.toMatch(/nichtkommerziell|CC BY-NC/);
  expect(calls("labs_acemusic_cpp_download")).toHaveLength(0);
});

it("keeps the options collapsed and leaves everything but the text to the model", async () => {
  dialog();
  await button("Song erzeugen");
  expect(field("quantization").closest("details")!.open).toBe(false);
  expect(field("quantization").value).toBe("Q8_0");
  expect(field("duration").min).toBe("5");
  expect(field("duration").max).toBe("600");
  enter("prompt", "Warmes Jazztrio");
  fireEvent.submit(field("prompt").form!);
  await screen.findByText(/in der Warteschlange/);
  expect(mocks.invoke).toHaveBeenCalledWith("generate", { request: {
    model_selection: selection("Q8_0"), prompt: "Warmes Jazztrio", instrumental: true, lyrics: "", duration: 120, seed: -1, variants: 1,
    flash: { language: undefined }, acemusic_cpp: { low_vram: false },
  } });
});

it("keeps the typed song while other weights are downloaded and then uses them", async () => {
  status = quantization => quantization === "BF16" ? missing("BF16") : ready("Q8_0");
  download = async () => { status = ready; };
  dialog();
  await button("Song erzeugen");
  fireEvent.click(screen.getByRole("switch", { name: "Mit Gesang", hidden: true }));
  enter("prompt", "Folk"); enter("lyrics", "[verse]\nHallo"); enter("flash_language", "de"); enter("flash_bpm", "90"); enter("duration", "600");
  enter("quantization", "BF16");
  fireEvent.click(screen.getByRole("switch", { name: "Low VRAM", hidden: true }));
  fireEvent.click(await button("Modell herunterladen"));
  await button("Song erzeugen");
  expect(mocks.invoke).toHaveBeenCalledWith("labs_acemusic_cpp_download", { quantization: "BF16" });
  expect(screen.getByText("GGUF BF16")).toBeTruthy();
  fireEvent.submit(field("prompt").form!);
  await waitFor(() => expect(calls("generate")).toHaveLength(1));
  expect(calls("generate")[0][1].request).toMatchObject({
    model_selection: selection("BF16"), prompt: "Folk", lyrics: "[verse]\nHallo", instrumental: false, duration: 600,
    flash: { bpm: 90, language: "de" }, acemusic_cpp: { low_vram: true },
  });
});

it("offers every published quantization under its original name and size", async () => {
  const gibibytes = { BF16: 10, Q8_0: 6, Q6_K: 5, Q5_K_M: 4 };
  status = quantization => ({ ...ready(quantization), total_bytes: gibibytes[quantization] * 1024 ** 3 });
  dialog();
  await screen.findByRole("option", { name: "Q5_K_M · 4 GiB", hidden: true });
  const options = [...field("quantization").querySelectorAll("option")].map(option => option.textContent);
  expect(options).toEqual(["BF16 · 10 GiB", "Q8_0 · 6 GiB", "Q6_K · 5 GiB", "Q5_K_M · 4 GiB"]);
  expect(field("quantization").value).toBe("Q8_0");
  enter("quantization", "Q5_K_M");
  expect(await screen.findByText("GGUF Q5_K_M")).toBeTruthy();
});

it("cancels the running download, even while other weights are chosen", async () => {
  status = missing;
  let fail!: (error: string) => void;
  download = () => new Promise((_, reject) => { fail = reject; });
  dialog();
  fireEvent.click(await button("Modell herunterladen"));
  await button("Abbrechen");
  enter("quantization", "BF16");
  await waitFor(() => expect(calls("labs_acemusic_cpp_status").some(([, args]) => args.quantization === "BF16")).toBe(true));
  fireEvent.click(await button("Abbrechen"));
  expect(mocks.invoke).toHaveBeenCalledWith("cancel_model_download", { selection: selection("Q8_0") });
  await act(async () => fail("Operation cancelled"));
  await button("Modell herunterladen");
  expect(screen.queryByRole("alert", { hidden: true })).toBeNull();
});

it("shows why a song was refused in the user's language", async () => {
  dialog();
  await button("Song erzeugen");
  mocks.invoke.mockImplementationOnce(async () => { throw "acemusic_cpp_text_too_long"; });
  enter("prompt", "Folk");
  fireEvent.submit(field("prompt").form!);
  expect(await screen.findByText(/höchstens 4.000 Zeichen und 8 KiB/)).toBeTruthy();
  expect(songErrorKey("acemusic_cpp_out_of_memory")).toBe("acemusic_cpp_out_of_memory");
});

it("explains engine failures in German and English", () => {
  const texts = I18N as unknown as Record<string, Record<string, string>>;
  for (const code of ["unavailable", "disabled", "labs_only", "unsupported_option", "invalid_options", "invalid_duration", "text_too_long",
    "device_unavailable", "model_invalid", "model_missing", "out_of_memory", "inference_failed", "invalid_answer", "timeout"]) {
    const key = `acemusic_cpp_${code}`;
    expect(texts.de[key], key).toBeTruthy();
    expect(texts.en[key], key).toBeTruthy();
    expect(texts.de[key], key).not.toBe(texts.en[key]);
  }
});

// @vitest-environment happy-dom
import { QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { acceptedTerms, termsFixture } from "../flash/test-support";
import { I18N, setLang } from "../i18n.js";
import { createAppQueryClient } from "../react/data";
import { I18nProvider } from "../react/i18n";
import type { LabsStatus, LanguageModel } from "./api";
import { FlashVulkanDialog } from "./FlashVulkanDialog";
import { LabsEngineSettings } from "./LabsEngineSettings";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), openUrl: vi.fn(), writeText: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: mocks.openUrl }));

const selection = { provider: "ace-music-flash", synthesis: "ace-music-flash-vulkan-bf16", language: "" };
const ready: LabsStatus = {
  selection, engine_revision: "c0ffee", unavailable_reason: null, models_ready: true,
  total_bytes: 10 * 1024 ** 3, missing_bytes: 0, free_bytes: 100 * 1024 ** 3, max_seconds: 30,
};
const report = '{\n  "result": "ok"\n}';
let status: LabsStatus | null, saved: boolean, latest: string | null;
let download: () => Promise<void>;
/** Answers for language models other than `lm`. */
let others: Partial<Record<LanguageModel, LabsStatus>>;
const calls = (name: string) => mocks.invoke.mock.calls.filter(([command]) => command === name);

beforeEach(() => {
  setLang("de");
  status = ready; others = {}; saved = true; latest = null;
  download = async () => { status = ready; };
  mocks.writeText.mockReset().mockResolvedValue(undefined);
  vi.stubGlobal("navigator", { ...navigator, clipboard: { writeText: mocks.writeText } });
  mocks.invoke.mockReset().mockImplementation(async (name: string, args: { language_model: LanguageModel }) => {
    if (name === "labs_flash_vulkan_status") return others[args.language_model] ?? status;
    if (name === "labs_flash_vulkan_report") return latest;
    if (name === "labs_flash_vulkan_download") return download();
    if (name === "get_settings") return { labs_flash_vulkan: saved };
    if (name === "flash_terms") return termsFixture;
    if (name === "flash_accept_terms") { status = { ...ready, models_ready: false, missing_bytes: 3 * 1024 ** 3 }; return acceptedTerms; }
    if (name === "generate") return { ids: ["song"] };
  });
});
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

function show(content: React.ReactNode, onSubmit = vi.fn()) {
  const client = createAppQueryClient();
  render(<QueryClientProvider client={client}><I18nProvider><form onSubmit={onSubmit}>{content}</form></I18nProvider></QueryClientProvider>);
  return { client, onSubmit };
}
const dialog = () => show(<FlashVulkanDialog onClose={() => {}} />);
const button = (name: string) => screen.findByRole("button", { name, hidden: true });
const field = (name: string) => document.querySelector<HTMLInputElement>(`[name="${name}"]`)!;
const enter = (name: string, value: string) => fireEvent.change(field(name), { target: { value } });

it("hides the switch in builds that do not offer the engine, even if it was saved", async () => {
  status = null;
  show(<LabsEngineSettings engine="labs_flash_vulkan" variant={{ language_model: "lm" }} Dialog={FlashVulkanDialog} enabled onChange={() => {}} />);
  await waitFor(() => expect(calls("labs_flash_vulkan_status")).toHaveLength(1));
  await act(async () => {});
  expect(screen.queryByRole("switch")).toBeNull();
  expect(screen.queryByRole("button")).toBeNull();
});

it("warns beside the switch and opens the window only after the setting was saved", async () => {
  saved = false;
  const change = vi.fn();
  show(<LabsEngineSettings engine="labs_flash_vulkan" variant={{ language_model: "lm" }} Dialog={FlashVulkanDialog} enabled onChange={change} />);
  fireEvent.click(await screen.findByRole("switch", { name: "ACE Music v1 Flash mit Vulkan" }));
  expect(change).toHaveBeenCalledWith(false);
  expect(screen.getByText("HIGHLY EXPERIMENTAL")).toBeTruthy();
  expect(screen.getByText(/Auf echten Windows-Grafikkarten ungeprüft/)).toBeTruthy();
  expect(screen.getByText(/Speichere die Einstellungen/)).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Labs-Fenster öffnen" })).toBeNull();
  cleanup();
  saved = true;
  show(<LabsEngineSettings engine="labs_flash_vulkan" variant={{ language_model: "lm" }} Dialog={FlashVulkanDialog} enabled onChange={change} />);
  fireEvent.click(await button("Labs-Fenster öffnen"));
  expect(await screen.findByText(/noch nie auf einer echten Windows-Grafikkarte geprüft/)).toBeTruthy();
});

it("asks for the license first and downloads only after another click", async () => {
  status = { ...ready, unavailable_reason: "flash_consent_required", models_ready: false, missing_bytes: 3 * 1024 ** 3 };
  dialog();
  const review = await button("Lizenz prüfen");
  await waitFor(() => expect((review as HTMLButtonElement).disabled).toBe(false));
  fireEvent.click(review);
  const checkbox = screen.getByRole<HTMLInputElement>("checkbox", { hidden: true });
  expect(checkbox.checked).toBe(false);
  const terms = within(checkbox.closest("dialog")!);
  const accept = terms.getAllByRole<HTMLButtonElement>("button", { hidden: true }).at(-1)!;
  expect(accept.disabled).toBe(true);
  fireEvent.click(checkbox);
  fireEvent.click(accept);
  const start = await button("Modell herunterladen");
  expect(mocks.invoke).toHaveBeenCalledWith("flash_accept_terms", { sha256: "shown-hash" });
  expect(screen.getByText(/müssen noch geladen werden: 3 GiB/)).toBeTruthy();
  expect(calls("labs_flash_vulkan_download")).toHaveLength(0);
  fireEvent.click(start);
  await button("Song erzeugen");
});

it("cancels exactly its own download without reporting an error", async () => {
  status = { ...ready, models_ready: false, missing_bytes: 1024 ** 3 };
  let fail!: (error: string) => void;
  download = () => new Promise((_, reject) => { fail = reject; });
  dialog();
  fireEvent.click(await button("Modell herunterladen"));
  fireEvent.click(await button("Abbrechen"));
  expect(mocks.invoke).toHaveBeenCalledWith("cancel_model_download", { selection });
  await act(async () => fail("Operation cancelled"));
  await button("Modell herunterladen");
  expect(screen.queryByRole("alert", { hidden: true })).toBeNull();
});

it("offers the report as soon as the graphics card is rejected", async () => {
  status = { ...ready, models_ready: false, missing_bytes: 1024 ** 3 };
  download = async () => { latest = report; throw "flash_vulkan_device_unavailable"; };
  dialog();
  const start = await button("Modell herunterladen");
  expect(screen.queryByRole("button", { name: "Testbericht kopieren", hidden: true })).toBeNull();
  fireEvent.click(start);
  expect(await screen.findByText(/keine geeignete Grafikkarte/)).toBeTruthy();
  await button("Testbericht kopieren");
});

it("says when the engine is missing or the disk is full", async () => {
  status = { ...ready, unavailable_reason: "engine_install_required" };
  dialog();
  expect(await screen.findByText(/ohne die Engine gebaut/)).toBeTruthy();
  cleanup();
  status = { ...ready, models_ready: false, missing_bytes: 2, free_bytes: 1 };
  dialog();
  expect((await button("Modell herunterladen") as HTMLButtonElement).disabled).toBe(true);
});

it("queues an instrumental with visible defaults and leaves the settings form alone", async () => {
  const { onSubmit } = dialog();
  await button("Song erzeugen");
  enter("prompt", "Warmes Jazztrio");
  expect(field("flash_language")).toBeNull();
  fireEvent.submit(field("prompt").form!);
  expect(await screen.findByText(/in der Warteschlange/)).toBeTruthy();
  expect(mocks.invoke).toHaveBeenCalledWith("generate", { request: {
    model_selection: selection, prompt: "Warmes Jazztrio", instrumental: true, lyrics: "", duration: 30, seed: -1, variants: 1,
    flash: { bpm: 120, keyscale: "C major", timesignature: "4", language: undefined },
  } });
  expect(onSubmit).not.toHaveBeenCalled();
});

it("sends lyrics with their language and offers no automatic choice", async () => {
  dialog();
  await button("Song erzeugen");
  fireEvent.click(screen.getByRole("switch", { name: "Mit Gesang", hidden: true }));
  for (const name of ["flash_keyscale", "flash_timesignature", "flash_language"]) {
    expect(field(name).querySelector('option[value=""]')).toBeNull();
  }
  expect(field("flash_bpm").required).toBe(true);
  enter("prompt", "Folk"); enter("lyrics", "[verse]\nHallo"); enter("flash_bpm", "90");
  enter("flash_keyscale", "D minor"); enter("duration", "12"); enter("seed", "7");
  fireEvent.submit(field("prompt").form!);
  await waitFor(() => expect(calls("generate")).toHaveLength(1));
  expect(calls("generate")[0][1].request).toMatchObject({
    lyrics: "[verse]\nHallo", instrumental: false, duration: 12, seed: 7,
    flash: { bpm: 90, keyscale: "D minor", timesignature: "4", language: "de" },
  });
});

it("offers every language model under its original name and size without choosing for the user", async () => {
  others = { "lm-int8": { ...ready, total_bytes: 9 * 1024 ** 3 }, "lm-int4": { ...ready, total_bytes: 8 * 1024 ** 3 } };
  dialog();
  await screen.findByRole("option", { name: "lm-int4 · 8 GiB", hidden: true });
  const options = [...field("language_model").querySelectorAll("option")].map(option => option.textContent);
  expect(options).toEqual(["lm · 10 GiB", "lm-int8 · 9 GiB", "lm-int4 · 8 GiB"]);
  expect(field("language_model").value).toBe("lm");
  expect(field("language_model").closest("details")!.open).toBe(false);
  expect(screen.getByText(/ändert nur das Sprachmodell.*senken aber nicht den Spitzenbedarf an Grafikspeicher/)).toBeTruthy();
});

it("downloads only the chosen language model and generates with it", async () => {
  const int4 = { ...ready, selection: { ...selection, synthesis: "ace-music-flash-vulkan-int4" } };
  others = { "lm-int4": { ...int4, models_ready: false, missing_bytes: 2 * 1024 ** 3 } };
  download = async () => { others = { "lm-int4": int4 }; };
  dialog();
  await button("Song erzeugen");
  enter("prompt", "Folk");
  enter("language_model", "lm-int4");
  expect(await screen.findByText(/müssen noch geladen werden: 2 GiB/)).toBeTruthy();
  fireEvent.click(await button("Modell herunterladen"));
  await button("Song erzeugen");
  expect(calls("labs_flash_vulkan_download")).toEqual([["labs_flash_vulkan_download", { language_model: "lm-int4" }]]);
  fireEvent.submit(field("prompt").form!);
  await waitFor(() => expect(calls("generate")).toHaveLength(1));
  expect(calls("generate")[0][1].request).toMatchObject({ prompt: "Folk", model_selection: int4.selection });
});

it("shows the whole report before it is copied and sends nothing", async () => {
  latest = report;
  dialog();
  fireEvent.click(await button("Testbericht kopieren"));
  expect(document.querySelector("pre")?.textContent).toBe(report);
  await screen.findByText("Testbericht kopiert");
  expect(mocks.writeText).toHaveBeenCalledWith(report);
  const commands = new Set(mocks.invoke.mock.calls.map(([name]) => name as string));
  expect([...commands].sort()).toEqual(["labs_flash_vulkan_report", "labs_flash_vulkan_status"]);
});

it("explains engine failures in German and English", () => {
  const texts = I18N as unknown as Record<string, Record<string, string>>;
  for (const code of ["crashed", "timeout", "device_unavailable", "model_invalid", "model_missing", "inference_failed", "output_failed", "invalid_answer", "invalid_request", "disabled", "unavailable", "labs_only"]) {
    const key = `flash_vulkan_${code}`;
    expect(texts.de[key], key).toBeTruthy();
    expect(texts.en[key], key).toBeTruthy();
    expect(texts.fr[key], key).toBe(texts.en[key]);
  }
});

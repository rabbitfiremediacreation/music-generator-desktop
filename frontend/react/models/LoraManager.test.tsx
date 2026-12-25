// @vitest-environment happy-dom
import { QueryClientProvider, onlineManager } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { confirm } from "@tauri-apps/plugin-dialog";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../../i18n.js";
import type { LoraAdapter, LoraSearchResult, LoraSuggestion, LoraSuggestions, ModelCatalog, ModelSelection } from "../../types";
import { createAppQueryClient } from "../data";
import { standard } from "../setup/fixtures";
import { LoraManager } from "./LoraManager";
import { catalogFixture, xl } from "./model-fixtures";

const ipc = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: ipc.invoke, convertFileSrc: (path: string) => path }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: vi.fn(async () => true) }));

const catalogId = "research-2026-12-08";
const revision = "cdc50b6a5a4a384d387dd91adfe47cd10f94aebb";
const repo = "TTS-AGI/acestep-vocals-lora";
const sourceUrl = `https://huggingface.co/${repo}/tree/${revision}`;
const readme = `https://huggingface.co/${repo}/blob/${revision}/README.md`;
const report = "https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/366";
const sft = "acestep-v15-sft";
const suggestions = (family: string, ...entries: LoraSuggestion[]): LoraSuggestions => ({
  catalog_id: catalogId, family, profile_available: true, suggestions: entries,
});

function suggestion(name: string, overrides?: Partial<LoraSuggestion>): LoraSuggestion {
  return {
    entry_id: `tts-${name.toLowerCase()}`, app_adapter_id: `adapter-${name.toLowerCase()}`, name,
    source: { repository: repo, revision, directory: `variants/${name}` }, source_url: `${sourceUrl}/variants/${name}`,
    family: sft, download_bytes: 352373174, license: { identifier: "Apache-2.0", evidence_url: readme },
    base_licenses: [{ repository: "ACE-Music/acestep-v15-sft", identifier: "MIT", evidence_url: null }],
    training_base_revision: null, canonical_base_repository: "ACE-Music/acestep-v15-sft", canonical_base_subdirectory: "",
    observed_base_revision: "c410d249e71ea9385a7b586865e65b1473e1098d", app_expected_base_revision: null, runtime_revisions: [],
    reviewed_at: "2026-12-08T06:07:38Z", evidence_urls: [readme], full_weights_sha256_verified: false,
    runtime: {
      status: "not_run", evidence_url: null, reported_at: null, app_build: null, os: null,
      adapter_revision_reported: null, base_revision_reported: null, base_synthesis_file_reported: null,
      engine_revision_reported: null, performed_by_this_audit: false,
    },
    status: "curated", show_by_default: true, installable: true, suggested_scale: 0.5,
    native_dcw_mapping: { "ace.dcw_scaler": 0, "ace.dcw_high_scaler": 0 }, notes_de: "",
    ...overrides,
  };
}

const d = suggestion("D_sft2b_r128", { entry_id: "tts-agi-acestep-vocals-d" });
d.runtime = { ...d.runtime, status: "community_reported", evidence_url: report, app_build: "daily-442", os: "Windows" };

function found(name: string, compatibility: LoraSearchResult["compatibility"] = "compatible"): LoraSearchResult {
  return { compatibility, adapter: {
    id: name, source: { repository: `author/${name}`, revision, directory: "" }, license: null,
    base: compatibility === "unknown" ? null : compatibility === "different_base" ? "acestep-v15-base" : sft,
    base_revision: null, bytes: 1024 * 1024,
  } };
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (value: Error) => void;
  const promise = new Promise<T>((pass, fail) => { resolve = pass; reject = fail; });
  return { promise, resolve, reject };
}

function mount(selection = standard, catalog: ModelCatalog = catalogFixture) {
  const client = createAppQueryClient();
  const view = (next: ModelSelection | null, current = catalog) => <QueryClientProvider client={client}>
    {next && <LoraManager catalog={current} selection={next} disabled={false} />}
  </QueryClientProvider>;
  const page = render(view(selection));
  openDisclosure("LoRA");
  return { client, select: (next: ModelSelection | null, current = catalog) => page.rerender(view(next, current)) };
}

function openDisclosure(label: string) {
  const details = screen.getByText(label, { selector: "summary" }).closest("details")!;
  details.open = true;
  fireEvent(details, new Event("toggle"));
}

function find(query: string) {
  const input = screen.getByRole("searchbox", { name: "LoRAs auf Hugging Face suchen" });
  fireEvent.change(input, { target: { value: query } });
  fireEvent.keyDown(input, { key: "Enter" });
}

beforeEach(() => {
  ipc.invoke.mockReset();
  vi.mocked(confirm).mockClear();
  setLang("de");
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "list_lora_suggestions") return args.selection.synthesis === standard.synthesis
      ? suggestions(sft, d) : suggestions("acestep-v15-xl-sft");
  });
});

afterEach(() => { cleanup(); onlineManager.setOnline(true); });

it("opens with the Standard SFT suggestion offline and explains the XL SFT catalog gap", async () => {
  onlineManager.setOnline(false);
  const { select } = mount();
  const card = within(await screen.findByRole("article", { name: d.name }));
  expect(card.getByRole("link", { name: d.name })).toHaveAttribute("href", d.source_url);
  expect(card.getByText(/336 MiB/)).toHaveTextContent(sft);
  expect(card.getByText(/Adapterlizenz Apache-2.0/)).toHaveTextContent(revision.slice(0, 12));
  expect(card.getByText("Quellen und Metadaten geprüft")).toBeVisible();
  expect(card.getByRole("link", { name: /Community-Test berichtet von Lee.*Daily-Build 442/ })).toHaveAttribute("href", report);
  expect(screen.queryByText("Lokal verifiziert")).toBeNull();
  openDisclosure("Prüfdetails");
  expect(card.getByText(revision, { selector: "code" })).toBeVisible();
  expect(card.getByText("Trainingsbasisrevision nicht angegeben")).toBeVisible();
  expect(card.getByText(/ACE-Music\/acestep-v15-sft · MIT/)).toBeVisible();
  expect(card.getByRole("link", { name: "ACE-Music/acestep-v15-sft" })).toHaveAttribute("href", `https://huggingface.co/ACE-Music/acestep-v15-sft/tree/${d.observed_base_revision}`);
  expect(card.getByText("ace.dcw_scaler=0")).toBeVisible();
  expect(ipc.invoke.mock.calls).toEqual([["list_lora_suggestions", { selection: standard }]]);

  select(xl);
  expect(await screen.findByText("Für XL SFT sind in diesem Katalog derzeit keine geprüften LoRAs verfügbar.")).toBeVisible();
  expect(screen.queryByRole("link", { name: d.name })).toBeNull();
  expect(screen.getByRole("searchbox")).toBeVisible();
  expect(ipc.invoke).toHaveBeenLastCalledWith("list_lora_suggestions", { selection: xl });
});

it("keeps F and G under the additional reviewed options", async () => {
  const family = "acestep-v15-base";
  const base = { ...standard, synthesis: "acestep-v15-base-Q8_0.gguf" };
  const h = suggestion("H_base2b_gr90", { family });
  const f = suggestion("F_base2b_lr5e5", { family, show_by_default: false });
  const g = suggestion("G_base2b_mlp", { family, show_by_default: false });
  ipc.invoke.mockResolvedValue(suggestions(family, h, f, g));
  mount(base);
  expect(await screen.findByRole("link", { name: h.name })).toBeVisible();
  expect(screen.queryByText(f.name)).toBeNull();
  expect(screen.queryByText(g.name)).toBeNull();
  openDisclosure("Weitere geprüfte Optionen");
  expect(screen.getByRole("link", { name: f.name })).toBeVisible();
  expect(screen.getByRole("link", { name: g.name })).toBeVisible();
  expect(screen.queryByText(/Community-Test berichtet/)).toBeNull();
});

it("requires opening the candidate list and distinguishes a rejected catalog pin", async () => {
  const selection = { provider: "audiocraft", synthesis: "musicgen-small", language: "" };
  const candidate = suggestion("MusicGen Small Afrobeats", { family: "musicgen-small", status: "candidate", show_by_default: false });
  ipc.invoke.mockImplementation(async name => {
    if (name === "list_lora_suggestions") return suggestions(candidate.family, candidate);
    if (name === "install_curated_lora") throw new Error("lora_catalog_pin_mismatch");
  });
  mount(selection);
  const trigger = `Herunterladen · ${candidate.name}`;
  expect(await screen.findByText("Zusätzliche Kandidaten")).toBeVisible();
  expect(screen.getByText("Für dieses Modell gibt es keine freigegebene LoRA-Empfehlung im Katalog.")).toBeVisible();
  expect(screen.queryByRole("button", { name: trigger })).toBeNull();
  openDisclosure("Zusätzliche Kandidaten");
  expect(screen.getByText("In dieser Prüfung wurde keine Generierung ausgeführt.")).toBeVisible();
  fireEvent.click(screen.getByRole("button", { name: trigger }));
  expect(await screen.findByRole("alert")).toHaveTextContent("Die gepinnte Quelle weicht vom LoRA-Katalog ab.");
  expect(ipc.invoke).toHaveBeenCalledWith("install_curated_lora", { selection, catalogId, entryId: candidate.entry_id });
  expect(ipc.invoke).not.toHaveBeenCalledWith("install_lora", expect.anything());
});

it.each([
  { status: "held", provider: "yue2", synthesis: "yue2-3b", family: "YuE2-3B", message: "Katalogdownload wegen ungeklärter Adapterlizenz gesperrt." },
  { status: "research_only", provider: "diffrhythm2", synthesis: "diffrhythm2/model.safetensors", family: "diffrhythm2", message: /Forschungseintrag/ },
] as const)("has no catalog install action for the $status entry", async ({ status, provider, synthesis, family, message }) => {
  const entry = suggestion("Restricted", { family, status, show_by_default: false, installable: false, license: { identifier: null, evidence_url: null } });
  ipc.invoke.mockResolvedValue(suggestions(family, entry));
  mount({ provider, synthesis, language: "" });
  await screen.findByText("Gesperrte Katalogeinträge");
  openDisclosure("Gesperrte Katalogeinträge");
  const card = within(screen.getByRole("article", { name: entry.name }));
  expect(card.getByText(message)).toBeVisible();
  expect(card.getByText(/Adapterlizenz Lizenz unbekannt · Adapterrevision/)).toBeVisible();
  expect(card.queryByRole("button")).toBeNull();
});

it("keeps offline errors, failed searches and missing hits independent of the catalog", async () => {
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "list_lora_suggestions") return suggestions(sft, d);
    if (args.query === "offline") throw new Error("lora_search_offline");
    if (args.query === "error") throw new Error("Hugging Face HTTP 503");
    return [];
  });
  mount();
  find("offline");
  expect(await screen.findByRole("alert")).toHaveTextContent("Offline. Hugging Face ist derzeit nicht erreichbar.");
  expect(screen.getByRole("link", { name: d.name })).toBeVisible();
  expect(screen.queryByText("Keine Adapter gefunden.")).toBeNull();
  find("error");
  expect(await screen.findByRole("alert")).toHaveTextContent("Die Hugging-Face-Suche ist fehlgeschlagen.");
  find("no hits");
  expect(await screen.findByText("Keine Adapter gefunden.")).toBeVisible();
  expect(screen.queryByRole("alert")).toBeNull();
  expect(screen.getByRole("link", { name: d.name })).toBeVisible();
});

it("rechecks installation availability when expert mode changes with the same selection", async () => {
  const { select } = mount();
  expect(await screen.findByRole("button", { name: `Herunterladen · ${d.name}` })).toBeEnabled();
  ipc.invoke.mockResolvedValue({ ...suggestions(sft, { ...d, installable: false }), profile_available: false });
  select(standard, { ...catalogFixture, expert_mode: false });
  expect(await screen.findByText("Für dieses Profil ist die LoRA-Installation nicht verfügbar.")).toBeVisible();
  expect(screen.queryByRole("button", { name: `Herunterladen · ${d.name}` })).toBeNull();
  expect(ipc.invoke.mock.calls).toEqual([
    ["list_lora_suggestions", { selection: standard }],
    ["list_lora_suggestions", { selection: standard }],
  ]);
});

it("ignores older requests and responses from a previous selection", async () => {
  const first = deferred<LoraSearchResult[]>();
  const slowSft = deferred<LoraSearchResult[]>();
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "list_lora_suggestions") return args.selection.synthesis === xl.synthesis ? suggestions("acestep-v15-xl-sft") : suggestions(sft, d);
    if (args.query === "older") return first.promise;
    if (args.query === "pending SFT") return slowSft.promise;
    return [found("latest")];
  });
  const { select } = mount();
  find("older");
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("search_loras", { query: "older", selection: standard }));
  find("newer");
  expect(await screen.findByRole("link", { name: "author/latest" })).toBeVisible();
  await act(async () => { first.resolve([found("obsolete")]); });
  expect(screen.queryByRole("link", { name: "author/obsolete" })).toBeNull();
  find("pending SFT");
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("search_loras", { query: "pending SFT", selection: standard }));
  select(xl);
  expect(screen.getByRole("searchbox")).toHaveValue("");
  await act(async () => { slowSft.resolve([found("old-SFT")]); });
  expect(screen.queryByRole("link", { name: "author/old-SFT" })).toBeNull();
  find("fresh XL");
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("search_loras", { query: "fresh XL", selection: xl }));
});

it("keeps the original download observable and cancellable across model switches and reopening", async () => {
  const download = deferred<void>();
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "list_lora_suggestions") return args.selection.synthesis === xl.synthesis ? suggestions("acestep-v15-xl-sft") : suggestions(sft, d);
    if (name === "install_curated_lora") return download.promise;
    if (name === "cancel_model_download") download.reject(new Error("Operation cancelled"));
  });
  const { client, select } = mount();
  fireEvent.click(await screen.findByRole("button", { name: `Herunterladen · ${d.name}` }));
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("install_curated_lora", { selection: standard, catalogId, entryId: d.entry_id }));
  act(() => client.setQueryData(["models", "lora-progress"], { file: "adapter_model.safetensors", phase: "downloading", downloaded: 12, total: 20, bytes_per_second: 0 }));
  select(xl);
  expect(await screen.findByRole("progressbar")).toHaveAttribute("value", "12");
  expect(screen.getByText(`${d.name} wird heruntergeladen …`)).toBeVisible();
  select(null);
  select({ provider: "text2midi", synthesis: "absent", language: "" });
  fireEvent.click(await screen.findByRole("button", { name: "Download abbrechen" }));
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("cancel_model_download", { scope: "lora", key: d.app_adapter_id }));
  await waitFor(() => expect(screen.queryByRole("progressbar")).toBeNull());
  expect(ipc.invoke).not.toHaveBeenCalledWith("use_models", expect.anything());
});

it("preserves manual results, installed markers, updates, removal and the local verification state", async () => {
  const good = { ...found("existing").adapter, verified: true };
  const bad = { ...found("damaged").adapter, verified: false };
  const manual = found("new");
  let inUse = true;
  ipc.invoke.mockImplementation(async name => {
    if (name === "list_lora_suggestions") return suggestions(sft, d);
    if (name === "search_loras") return [manual, { adapter: good, compatibility: "compatible" }, found("different", "different_base"), found("unknown", "unknown")];
    if (name === "remove_lora" && inUse) throw new Error("lora_in_use");
  });
  mount(standard, { ...catalogFixture, loras: [good, bad] });
  expect(screen.getByText("Lokal verifiziert")).toBeVisible();
  expect(screen.getByText("Lokale Installation beschädigt oder nicht verifiziert.")).toBeVisible();
  const installed = within(screen.getByRole("region", { name: "Installierte LoRAs" }));
  const existing = within(installed.getByRole("link", { name: "author/existing" }).closest("article")!);
  fireEvent.click(existing.getByRole("button", { name: "Nach Updates suchen" }));
  expect(await screen.findByRole("button", { name: "Installiert · author/existing" })).toBeDisabled();
  expect(ipc.invoke).toHaveBeenCalledWith("search_loras", { query: good.source.repository, selection: standard });
  expect(screen.getByRole("link", { name: "author/different" })).not.toBeVisible();
  openDisclosure("Andere Suchtreffer");
  expect(screen.getByText("Passt zu einer anderen Basis.")).toBeVisible();
  expect(screen.getByText("Kompatibilität unbekannt.")).toBeVisible();
  expect(screen.getByRole("button", { name: "Herunterladen · author/different" })).toBeDisabled();
  fireEvent.click(screen.getByRole("button", { name: "Herunterladen · author/new" }));
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("install_lora", { selection: standard, source: manual.adapter.source }));
  const remove = existing.getByRole("button", { name: "Löschen" });
  await waitFor(() => expect(remove).toBeEnabled());
  fireEvent.click(remove);
  expect(await screen.findByRole("alert")).toHaveTextContent("Ein wartender oder laufender Auftrag verwendet diese Revision.");
  expect(confirm).toHaveBeenCalledWith(expect.stringContaining("author/existing"), expect.anything());
  expect(ipc.invoke).toHaveBeenCalledWith("remove_lora", { id: good.id });
  inUse = false;
  fireEvent.click(remove);
  await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
});

it("recognises the model of an own LoRA and says where it can be found", async () => {
  const own = (base: string): LoraAdapter => ({
    id: base, source: { repository: "Küstennacht", revision: base, directory: "", local: true }, license: null, base, base_revision: null, bytes: 1024 * 1024,
    verified: true, trained: { trainer: "ace-step", step: 250, rank: 32, alpha: 64, trigger: null },
  });
  let imported: LoraAdapter | null = own("stable-audio-3-small-music");
  ipc.invoke.mockImplementation(async name => name === "import_lora" ? imported : suggestions(sft));
  mount(standard, { ...catalogFixture, loras: [own(sft)] });
  const installed = within(await screen.findByRole("region", { name: "Installierte LoRAs" }));
  expect(installed.getByText("Küstennacht")).toBeVisible();
  expect(installed.getByText("Auf diesem Computer trainiert · Schritt 250 · Rang 32 · Alpha 64")).toBeVisible();
  expect(installed.queryByRole("link")).toBeNull();
  expect(installed.queryByRole("button", { name: "Nach Updates suchen" })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Ordner wählen" }));
  expect(await screen.findByText("„Küstennacht“ gehört zu Stable Audio 3 Small Music und steht jetzt dort zur Auswahl.")).toBeVisible();
  expect(ipc.invoke).toHaveBeenCalledWith("import_lora", { title: "Ordner wählen", folder: true });
  imported = own(sft);
  fireEvent.click(screen.getByRole("button", { name: "Datei wählen" }));
  await waitFor(() => expect(screen.queryByText(/gehört zu/)).toBeNull());
});

it("explains why the files of a LoRA were refused", async () => {
  ipc.invoke.mockImplementation(async name => { if (name === "import_lora") throw new Error("lora_ambiguous_base"); return suggestions(sft); });
  mount();
  fireEvent.click(await screen.findByRole("button", { name: "Datei wählen" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("nennen zwei verschiedene Modelle");
});

// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang, t } from "../i18n.js";
import { policyUnavailableText } from "../model-unavailable";
import { catalogWithFlash, saved } from "../react/models/model-fixtures";
import { ModelControls } from "../react/models/ModelControls";
import { ModelManager } from "../react/models/ModelManager";
import { ModelPickerBar } from "../react/models/ModelPickerBar";
import { EnginesSettings } from "../react/settings/EnginesSettings";
import { standard } from "../react/setup/fixtures";
import type { EnginePackage } from "../types";
import { AceMusicCredits, FlashModelName } from "./AceMusicLink";
import { FlashEngineRow } from "./FlashEngineRow";
import { FlashTermsDialog } from "./FlashTermsDialog";
import { flashVariants } from "./profile";
import { acceptedTerms, renderFlash, statusFixture, termsFixture } from "./test-support";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), openUrl: vi.fn(), confirm: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: mocks.openUrl }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: mocks.confirm }));

let catalog = catalogWithFlash(), terms = termsFixture, status = statusFixture, packages: EnginePackage[] = [];
const commands = () => mocks.invoke.mock.calls.map(([name]) => name as string);
const changes = () => commands().filter(name => /^flash_(accept|install|reset|remove|clear)|use_models|select_models/.test(name));
beforeEach(() => {
  setLang("de");
  catalog = catalogWithFlash(); terms = termsFixture; status = statusFixture; packages = [];
  mocks.openUrl.mockReset().mockResolvedValue(undefined); mocks.confirm.mockReset().mockResolvedValue(true);
  mocks.invoke.mockReset().mockImplementation(async (name: string, args?: Record<string, unknown>) => {
    if (name === "model_catalog") return catalog;
    if (name === "get_settings") return { ...saved(), expert_mode: false };
    if (name === "discover_hugging_face_models") return { candidates: [], unavailable_repositories: [] };
    if (name === "engine_package_status") return packages;
    if (name === "flash_terms") return terms;
    if (name === "flash_status") return status;
    if (name === "flash_accept_terms") { terms = acceptedTerms; return terms; }
    if (name === "flash_install_runtime") { status = { ...status, installed: true }; catalog = catalogWithFlash(null); return undefined; }
    if (name === "use_models") return args!.selection;
  });
});
afterEach(cleanup);

const manager = () => renderFlash(<ModelManager selection={null} currentSelection={null} selectionRevision={0} onUse={() => {}} />);
async function chooseFlash() {
  fireEvent.click(await screen.findByRole("button", { name: "ACE Music v1 Flash" }));
  return screen.findByRole("button", { name: "Lizenz prüfen und installieren" });
}

it("offers Flash as one picker entry with only the variants of this system", async () => {
  manager();
  await chooseFlash();
  expect(screen.getAllByRole("button", { name: "ACE Music v1 Flash" })).toHaveLength(1);
  expect(screen.getAllByRole("radio").map(radio => (radio as HTMLInputElement).value)).toEqual(["ace-music-flash-mlx-4bit", "ace-music-flash-mlx-8bit"]);
  expect(await screen.findByText(/Empfohlen für diesen Rechner: MLX 4-bit/)).toBeTruthy();
  expect(screen.getByText(/Runtime-Download: mindestens/)).toBeTruthy();
  expect(changes()).toEqual([]);
});

it("installs only after the user read and actively accepted the displayed license", async () => {
  manager();
  fireEvent.click(await chooseFlash());
  const dialog = within(await screen.findByRole("dialog", { hidden: true }));
  const accept = dialog.getByRole<HTMLButtonElement>("button", { name: "Zustimmen und installieren", hidden: true });
  const checkbox = dialog.getByRole<HTMLInputElement>("checkbox", { hidden: true });
  expect(checkbox.checked).toBe(false);
  expect(accept.disabled).toBe(true);
  fireEvent.click(accept);
  expect(changes()).toEqual([]);
  fireEvent.click(checkbox);
  fireEvent.click(accept);
  await waitFor(() => expect(changes()).toEqual(["flash_accept_terms", "flash_install_runtime", "use_models"]));
  expect(mocks.invoke).toHaveBeenCalledWith("flash_accept_terms", { sha256: "shown-hash" });
  expect(mocks.invoke).toHaveBeenCalledWith("use_models", { selection: catalog.profiles![0].selection });
});

it("names the graphics memory shortfall instead of offering an installation", async () => {
  catalog = catalogWithFlash("This model profile needs at least 7.5 GiB of graphics memory; this computer has 6 GiB.");
  catalog.profiles!.forEach(profile => { profile.unavailable_vram = { required_bytes: 7.5 * 1024 ** 3, available_bytes: 6 * 1024 ** 3 }; });
  manager();
  fireEvent.click(await screen.findByRole("button", { name: "ACE Music v1 Flash" }));
  expect(await screen.findByText("Benötigt mindestens 7,5 GiB Grafikspeicher (dieser Rechner: 6 GiB).")).toBeTruthy();
  expect(screen.queryByText(/Laufzeitprüfung|graphics memory/)).toBeNull();
  expect(screen.queryByRole("button", { name: "Lizenz prüfen und installieren" })).toBeNull();
});

it("marks the native engine as experimental and needs only the license for it", async () => {
  catalog.profiles = catalog.profiles!.map(profile => profile.experimental ? { ...profile, engine_installed: true } : profile);
  const native = catalog.profiles.find(profile => profile.experimental)!;
  manager();
  const entry = await screen.findByRole("button", { name: "ACE Music v1 Flash · Native MLX" });
  expect(within(entry).getByText("Experimentell")).toBeTruthy();
  expect(within(screen.getByRole("button", { name: "ACE Music v1 Flash" })).queryByText("Experimentell")).toBeNull();
  fireEvent.click(entry);
  fireEvent.click(await screen.findByRole("button", { name: "Lizenz prüfen und installieren" }));
  expect(screen.queryByText(/Runtime-Download|Empfohlen für diesen Rechner/)).toBeNull();
  expect(screen.getByText(/Experimentelle Engine dieser App/)).toBeTruthy();
  const dialog = within(await screen.findByRole("dialog", { hidden: true }));
  fireEvent.click(dialog.getByRole("checkbox", { hidden: true }));
  fireEvent.click(dialog.getByRole("button", { name: "Zustimmen und installieren", hidden: true }));
  await waitFor(() => expect(changes()).toEqual(["flash_accept_terms", "use_models"]));
  expect(mocks.invoke).toHaveBeenCalledWith("use_models", { selection: native.selection });
});

it("installs the missing native engine together with its model and marks it as ONE", async () => {
  catalog.profiles = catalog.profiles!.map(profile => profile.runtime.open_native ? { ...profile, engine_package: "flash-mlx" } : profile);
  const native = catalog.profiles.find(profile => profile.runtime.open_native)!;
  packages = [{ id: "flash-mlx", bytes: 14 * 1024 ** 2, installed: false } as EnginePackage];
  manager();
  const entry = await screen.findByRole("button", { name: "ACE Music v1 Flash · Native MLX" });
  expect(within(entry).getByTitle("Open Native Engines").textContent).toBe("ONE");
  expect(within(entry).getByText(/ohne Python · Engine fehlt/)).toBeTruthy();
  expect(within(screen.getByRole("button", { name: "ACE Music v1 Flash" })).queryByTitle("Open Native Engines")).toBeNull();
  fireEvent.click(entry);
  fireEvent.click(await screen.findByRole("button", { name: "Lizenz prüfen und installieren" }));
  const dialog = within(await screen.findByRole("dialog", { hidden: true }));
  fireEvent.click(dialog.getByRole("checkbox", { hidden: true }));
  expect(commands()).not.toContain("install_engine_package");
  fireEvent.click(dialog.getByRole("button", { name: "Zustimmen und installieren", hidden: true }));
  await waitFor(() => expect(commands().filter(name => /^flash_accept|^install_|^use_models/.test(name)))
    .toEqual(["flash_accept_terms", "install_engine_package", "use_models"]));
  expect(mocks.invoke).toHaveBeenCalledWith("use_models", { selection: native.selection });
});

it("hides the native engine in builds without it", async () => {
  manager();
  await chooseFlash();
  expect(screen.queryByRole("button", { name: /Native MLX/ })).toBeNull();
});

it("changes nothing when the user declines", async () => {
  manager();
  fireEvent.click(await chooseFlash());
  const dialog = within(await screen.findByRole("dialog", { hidden: true }));
  fireEvent.click(dialog.getByRole("button", { name: "Abbrechen", hidden: true }));
  await waitFor(() => expect(screen.queryByRole("dialog", { hidden: true })).toBeNull());
  expect(changes()).toEqual([]);
});

it("does not start anything on an unsupported system", async () => {
  status = { ...statusFixture, unsupported_reason: "flash_macos_release_pending" };
  manager();
  expect((await chooseFlash() as HTMLButtonElement).disabled).toBe(true);
  expect(screen.getByText(/Apples App-Sandbox/)).toBeTruthy();
});

it("shows the full license, its official source and every required point of the summary", () => {
  renderFlash(<FlashTermsDialog terms={termsFixture} onAccept={() => {}} onClose={() => {}} />);
  expect(screen.getByRole("button", { name: "Zustimmen und aktivieren", hidden: true })).toBeTruthy();
  expect(screen.getByRole("region", { name: "Vollständige Lizenz mit allen Anhängen lesen", hidden: true }).textContent).toBe(termsFixture.text);
  const full = screen.getByText("Vollständige Lizenz mit allen Anhängen lesen").closest("details")!;
  expect(full.open).toBe(false);
  expect(screen.getByRole("checkbox", { hidden: true }).closest("details")).toBeNull();
  fireEvent.click(screen.getByRole("link", { name: "Offizielle Quelle", hidden: true }));
  expect(mocks.openUrl).toHaveBeenCalledWith(termsFixture.source_url);
  const content = document.body.textContent!;
  for (const point of ["veröffentlichen und verkaufen", "keinen Anspruch", "exklusiv", "Rechte an Texten, Aufnahmen, Kompositionen, Stimmen",
    "realen Künstler", "500.000 USD", "innerhalb von 30 Tagen", "support@acemusic.ai", "90 Tage", "Bruttogesamtumsatz", "verbundener Unternehmen",
    "Geschäftskunden", "Spoofing", "weder Link noch Namensnennung", "Acceptable Use Policy"]) expect(content).toContain(point);
});

it("links the exact attribution text to ACE Music in the default browser", () => {
  renderFlash(<><FlashModelName name="ACE Music v1 Flash · MLX 4-bit" /><AceMusicCredits /></>);
  const links = screen.getAllByRole("link", { name: "ACE Music" });
  expect(links).toHaveLength(2);
  for (const link of links) {
    expect(link.textContent).toBe("ACE Music");
    expect(link.getAttribute("href")).toBe("https://acemusic.ai");
    expect(link.getAttribute("title")).toBeNull();
    fireEvent.click(link);
  }
  expect(mocks.openUrl.mock.calls).toEqual([["https://acemusic.ai"], ["https://acemusic.ai"]]);
});

it.each([[true, 1], [false, 0]])("shows the attribution below the model button only for Flash (%s)", (flash, count) => {
  renderFlash(<ModelPickerBar scope="creator" selection={flash ? catalog.profiles![0].selection : standard} options={[]}
    loading={false} disabled={false} allowed onChange={vi.fn()} onManage={vi.fn()} />);
  expect(screen.getByRole("button", { name: "Modelle wählen" }).parentElement!.querySelectorAll(":scope > .ace-music-link")).toHaveLength(count);
});

it("manages an installed runtime and resets the agreement only after confirmation", async () => {
  terms = acceptedTerms;
  status = { ...statusFixture, installed: true, runtime_bytes: 1024 ** 3, sessions_bytes: 1024 ** 2, folders: ["/data/flash", "/mg-flash"] };
  catalog = catalogWithFlash(null);
  renderFlash(<table><tbody><FlashEngineRow onOpenModels={() => {}} /></tbody></table>);
  expect(await screen.findByText("Installiert")).toBeTruthy();
  expect(screen.queryByText(/Bestätigt am/)).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Verwalten · ACE Music v1 Flash" }));
  expect(screen.getByText(/Bestätigt am/)).toBeTruthy();
  for (const folder of ["/data/flash", "/mg-flash"]) expect(screen.getByText(folder)).toBeTruthy();
  expect(screen.getByText("Größe vom Hersteller nicht angegeben")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Prüfen" }));
  expect(await screen.findByText("Die Runtime-Dateien sind vollständig.")).toBeTruthy();
  mocks.confirm.mockResolvedValueOnce(false);
  fireEvent.click(screen.getByRole("button", { name: "Zustimmung zurücksetzen" }));
  await waitFor(() => expect(mocks.confirm).toHaveBeenCalledTimes(1));
  expect(changes()).toEqual([]);
  await waitFor(() => expect(screen.getByRole<HTMLButtonElement>("button", { name: "Zustimmung zurücksetzen" }).disabled).toBe(false));
  fireEvent.click(screen.getByRole("button", { name: "Zustimmung zurücksetzen" }));
  await waitFor(() => expect(changes()).toEqual(["flash_reset_consent"]));
  await waitFor(() => expect(screen.getByRole<HTMLButtonElement>("button", { name: "Reparieren" }).disabled).toBe(false));
  fireEvent.click(screen.getByRole("button", { name: "Reparieren" }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_install_runtime", { repair: true }));
});

it.each([
  ["windows", []],
  ["linux", ["ace-music-flash-int4", "ace-music-flash-int8", "ace-music-flash-bf16"]],
  ["macos", ["ace-music-flash-mlx-4bit", "ace-music-flash-mlx-8bit"]],
])("offers the service variants of the catalog on %s", (platform, expected) => {
  const flash = catalogWithFlash();
  const variants = flashVariants({ ...flash, hardware: { ...flash.hardware, platform } });
  expect(variants.map(({ profile }) => profile.selection.synthesis)).toEqual(expected);
});

const engineRow = (platform: string) => {
  catalog = { ...catalog, hardware: { ...catalog.hardware, platform } };
  renderFlash(<table><tbody><FlashEngineRow onOpenModels={() => {}} /></tbody></table>);
};

it("explains on Windows why Flash is withheld and still removes an existing runtime and its intermediate results", async () => {
  terms = acceptedTerms;
  status = { ...statusFixture, installed: true, unsupported_reason: "flash_windows_on_hold", runtime_bytes: 1024 ** 3, sessions_bytes: 1024 ** 2 };
  engineRow("windows");
  expect(await screen.findByText(/gibt es vorerst nicht für Windows, weil die Windows-Sicherheit/)).toBeTruthy();
  expect(screen.getByText("Hier nicht verfügbar")).toBeTruthy();
  expect(screen.queryByRole("button", { name: /^Installieren/ })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Verwalten · ACE Music v1 Flash" }));
  for (const name of ["Prüfen", "Reparieren"]) expect(screen.getByRole<HTMLButtonElement>("button", { name }).disabled).toBe(true);
  expect(screen.queryByText(/Unter Linux/)).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Runtime entfernen" }));
  await waitFor(() => expect(changes()).toEqual(["flash_remove_runtime"]));
  await waitFor(() => expect(screen.getByRole<HTMLButtonElement>("button", { name: "Zwischenergebnisse löschen" }).disabled).toBe(false));
  fireEvent.click(screen.getByRole("button", { name: "Zwischenergebnisse löschen" }));
  await waitFor(() => expect(changes()).toEqual(["flash_remove_runtime", "flash_clear_sessions"]));
});

it("offers no agreement on Windows after the license was reset", async () => {
  status = { ...statusFixture, installed: true, unsupported_reason: "flash_windows_on_hold", runtime_bytes: 1024 ** 3 };
  engineRow("windows");
  fireEvent.click(await screen.findByRole("button", { name: "Verwalten · ACE Music v1 Flash" }));
  expect(screen.getByRole("button", { name: "Runtime entfernen" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Lizenz ansehen" })).toBeNull();
});

it("explains a saved Flash selection on Windows instead of asking for an engine", async () => {
  const flash = catalogWithFlash("flash_windows_on_hold");
  catalog = { ...flash, hardware: { ...flash.hardware, platform: "windows" } };
  const int4 = catalog.profiles!.find(profile => profile.selection.synthesis === "ace-music-flash-int4")!.selection;
  renderFlash(<ModelControls selection={int4} onSelectionChange={() => {}} onManage={() => {}} onOpenEngines={vi.fn()} />);
  expect(await screen.findByText(/gibt es vorerst nicht für Windows/)).toBeTruthy();
  expect(screen.queryByText(t("engine_install_required"))).toBeNull();
  expect(screen.queryByText(t("expert_mode_required"))).toBeNull();
  expect(screen.queryByRole("button", { name: t("settings_page_engines") })).toBeNull();
});

it("names only Flash reasons of the generation policy and keeps others general", () => {
  expect(policyUnavailableText("flash_windows_on_hold", t)).toMatch(/gibt es vorerst nicht für Windows/);
  expect(policyUnavailableText("This model profile needs at least 32 GiB of RAM; this computer has 16 GiB.", t)).toBe(t("provider_unavailable"));
  expect(policyUnavailableText(null, t)).toBe(t("provider_unavailable"));
});

it("notes on Linux without unfolding the card that Flash is untested on real hardware", async () => {
  engineRow("linux");
  expect(await screen.findByText(/Unter Linux noch nicht auf echter Hardware getestet/)).toBeTruthy();
  expect(screen.getByRole("button", { name: "Verwalten · ACE Music v1 Flash" }).getAttribute("aria-expanded")).toBe("false");
  expect(screen.getByRole("link", { name: "#412" }).getAttribute("href")).toBe("https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/412");
});

it("adds no Linux note on macOS", async () => {
  engineRow("macos");
  fireEvent.click(await screen.findByRole("button", { name: "Verwalten · ACE Music v1 Flash" }));
  expect(await screen.findByText("Modellvarianten")).toBeTruthy();
  expect(screen.queryByText(/Unter Linux/)).toBeNull();
  expect(screen.queryByRole("link", { name: "#412" })).toBeNull();
});

it("installs the engine package of the runtime only through its own row with the license", async () => {
  const engine = { bytes: 1024 ** 2, installed: false, update_available: false, removable: false };
  packages = ["flash-mlx", "flash-runtime"].map(id => ({ ...engine, id }) as EnginePackage);
  status = { ...statusFixture, components: [{ name: "package", version: "0.3.2", source: "https://github.com/ACE-Music", license: "Apache-2.0", bytes: 220 * 1024 ** 2 }] };
  renderFlash(<EnginesSettings onOpenModels={() => {}} />);
  expect(await screen.findByRole("button", { name: "Installieren · MLX · ACE Music v1 Flash · Native MLX" })).toBeTruthy();
  expect(screen.getAllByTitle("Open Native Engines")).toHaveLength(1);
  fireEvent.click(await screen.findByRole("button", { name: "Installieren · ACE Music v1 Flash" }));
  expect(await screen.findByRole("dialog", { hidden: true })).toBeTruthy();
  expect(screen.getByText("220 MiB")).toBeTruthy();
  expect(screen.queryByText("flash-runtime")).toBeNull();
  expect(changes()).toEqual([]);
});

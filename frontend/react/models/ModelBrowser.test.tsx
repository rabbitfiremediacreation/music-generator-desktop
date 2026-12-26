// @vitest-environment happy-dom
import { useState } from "react";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang, t } from "../../i18n.js";
import type { ModelCatalog, ModelSelection } from "../../types";
import { catalogFixture, catalogWithHeartMuLa, catalogWithStableAudio } from "./model-fixtures";
import { standard } from "../setup/fixtures";
import { ModelBrowser } from "./ModelBrowser";

beforeEach(() => setLang("en"));
afterEach(cleanup);
const changed = vi.fn();
function mount(catalog: ModelCatalog = structuredClone(catalogFixture), busy = false) {
  catalog.hardware = { ...catalog.hardware, ram_bytes: 64 * 1024 ** 3 };
  changed.mockClear();
  function Harness() {
    const [draft, setDraft] = useState<ModelSelection>(standard), [compatible, setCompatible] = useState(true);
    return <form><ModelBrowser catalog={catalog} draft={draft} compatibleOnly={compatible} onCompatibleChange={setCompatible} busy={busy} onChange={value => { changed(value); setDraft(value); }}><output aria-label="draft">{draft.synthesis}</output></ModelBrowser></form>;
  }
  render(<Harness />);
}

it("selects a searched family in the details without applying or downloading it", () => {
  mount();
  fireEvent.change(screen.getByRole("searchbox", { name: t("browser_search") }), { target: { value: "XL SFT Q5" } });
  fireEvent.click(screen.getByRole("button", { name: "XL SFT" }));
  expect(screen.getByRole("heading", { name: "XL SFT" })).toBeTruthy();
  expect(screen.getByLabelText("draft").textContent).toBe("acestep-v15-xl-sft-Q5_K_M.gguf");
  expect(changed).toHaveBeenCalledOnce();
  expect(screen.getByRole("button", { name: "XL SFT" }).getAttribute("aria-pressed")).toBe("true");
});

it("finds and selects native models in the list without a provider dropdown", () => {
  const catalog = catalogWithHeartMuLa();
  const model = catalog.profiles![0];
  mount(catalog);
  expect(screen.queryByRole("combobox")).toBeNull();
  fireEvent.change(screen.getByRole("searchbox"), { target: { value: model.upstream_sources[0].repository } });
  const results = within(screen.getByRole("list", { name: t("browser_catalog") }));
  fireEvent.click(results.getByRole("button", { name: model.name }));
  expect(screen.getByRole("heading", { name: model.name })).toBeTruthy();
  expect(changed).toHaveBeenCalledWith(model.selection);
  expect(results.queryByRole("button", { name: "SFT" })).toBeNull();
});

it("shows only installed families and leaves the selection intact when a search has no results", () => {
  const catalog = structuredClone(catalogFixture);
  catalog.models = catalog.models.map(model => ({ ...model, verified: model.file === standard.synthesis }));
  mount(catalog);
  fireEvent.click(screen.getByRole("button", { name: t("browser_installed") }));
  expect(within(screen.getByRole("list", { name: t("browser_catalog") })).getAllByRole("button")).toHaveLength(1);
  fireEvent.change(screen.getByRole("searchbox"), { target: { value: "no-match" } });
  expect(screen.getByText(t("browser_empty"))).toBeTruthy();
  expect(screen.getByRole("heading", { name: "SFT" })).toBeTruthy();
  expect(changed).not.toHaveBeenCalled();
});

it("prevents Enter in the search field from submitting settings", () => {
  mount();
  const key = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
  fireEvent(screen.getByRole("searchbox"), key);
  expect(key.defaultPrevented).toBe(true);
  expect(changed).not.toHaveBeenCalled();
});

it("blocks changing a family while a download is running", () => {
  mount(undefined, true);
  const button = screen.getByRole("button", { name: "XL SFT" }) as HTMLButtonElement;
  expect(button.disabled).toBe(true);
  fireEvent.click(button);
  expect(changed).not.toHaveBeenCalled();
});

it("separates the music models from the optional special models", () => {
  mount(catalogWithStableAudio(true));
  const music = within(screen.getByRole("list", { name: "Music models One required" }));
  const special = within(screen.getByRole("list", { name: "Special models Optional" }));
  expect(music.getByRole("button", { name: "Stable Audio 3 Small Music" })).toHaveAccessibleDescription("Instrumental music");
  expect(special.getAllByRole("button").map(button => button.getAttribute("aria-label"))).toEqual(["Stable Audio 3 Small SFX"]);
  expect(special.getByRole("button")).toHaveAccessibleDescription("Sound effects");
});

it("shows what a model is for instead of variant counts outside Expert Mode", () => {
  mount({ ...structuredClone(catalogFixture), expert_mode: false });
  expect(screen.getByRole("button", { name: "SFT" })).toHaveAccessibleDescription("Songs with vocals · Recommended");
  expect(screen.queryByText("Special models")).toBeNull();
});

it("keeps variant counts in Expert Mode", () => {
  mount();
  expect(screen.getByRole("button", { name: "SFT" })).toHaveAccessibleDescription(/5 variants · 5 installed/);
});

it("explains a recommendation and drops the reason for other models", () => {
  mount();
  expect(screen.getByText(/^Creates songs from lyrics .* Recommended: /)).toBeVisible();
  fireEvent.click(screen.getByRole("button", { name: "Turbo" }));
  expect(screen.getByText("Creates songs from lyrics and a style description, in most cases also without vocals.")).toBeVisible();
});

it("reaches special models with the keyboard without applying anything", async () => {
  const user = userEvent.setup();
  mount(catalogWithStableAudio(true));
  const effects = screen.getByRole("button", { name: "Stable Audio 3 Small SFX" });
  screen.getByRole("button", { name: "Stable Audio 3 Medium" }).focus();
  await user.tab();
  expect(effects).toHaveFocus();
  expect(changed).not.toHaveBeenCalled();
  await user.keyboard("{Enter}");
  expect(effects).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByText(/^Creates short sounds, not songs\./)).toBeVisible();
});

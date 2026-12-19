// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it } from "vitest";
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { setLang, t } from "../../i18n.js";
import type { ModelCatalog } from "../../types";
import { standard } from "../setup/fixtures";
import { catalogWithNativeProfiles } from "./model-fixtures";
import { handlers, ipc, mountControls, openInstalled, resetDesktop, xl } from "./test-support";

let catalog: ModelCatalog;
beforeEach(() => {
  resetDesktop(); setLang("de");
  catalog = catalogWithNativeProfiles();
  const invoke = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation(async (name, args) => name === "model_catalog" ? structuredClone(catalog) : invoke(name, args));
});
afterEach(cleanup);

/** Put `files` on disk without a valid checksum proof. */
function copied(files: string[]) {
  catalog.models = catalog.models.map(model => files.includes(model.file) ? { ...model, present: true, verified: false } : model);
}
async function ready() { await waitFor(() => expect((screen.getByRole("combobox") as HTMLSelectElement).disabled).toBe(false)); }
const hint = () => screen.queryByText(t("model_verify_hint"));
const openList = () => fireEvent.click(screen.getByRole("button", { name: t("models_installed_title") }));

it("leads to the installed models and disappears after the check", async () => {
  copied(catalog.profiles![0].files);
  mountControls(); await ready();
  expect(hint()).toBeTruthy();
  openList();
  expect(openInstalled).toHaveBeenCalledWith("music");
  catalog.models = catalog.models.map(model => ({ ...model, verified: model.present }));
  act(() => handlers.get("models-changed")!({ payload: undefined }));
  await waitFor(() => expect(hint()).toBeNull());
});

it("opens the language models when only one of them waits", async () => {
  copied([standard.language]);
  mountControls(); await screen.findByText(t("model_verify_hint"));
  openList();
  expect(openInstalled).toHaveBeenCalledWith("text");
});

it("stays away while nothing waits or only parts and unrelated models do", async () => {
  mountControls(); await ready();
  expect(hint()).toBeNull();
  copied(catalog.profiles![0].files.slice(1));
  catalog.title_model = { ...catalog.title_model, present: true, verified: false };
  catalog.models.find(model => model.file === xl.synthesis)!.present = false;
  catalog.models.find(model => model.file === xl.synthesis)!.verified = false;
  act(() => handlers.get("models-changed")!({ payload: undefined }));
  await waitFor(() => expect([...screen.getByRole("combobox").querySelectorAll("option")].some(option => option.textContent?.includes("XL"))).toBe(false));
  expect(hint()).toBeNull();
});

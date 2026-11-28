// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../../i18n.js";
import type { ModelsFolderPreview } from "../../types";
import { createAppQueryClient } from "../data";
import { saved } from "../models/model-fixtures";
import { ModelsFolderSetting } from "./ModelsFolderSetting";

const ipc = vi.hoisted(() => ({ invoke: vi.fn(), open: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: ipc.invoke, convertFileSrc: (path: string) => path }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: ipc.open }));

const target = "/Volumes/Extern/models";
let preview: ModelsFolderPreview;
beforeEach(() => {
  vi.resetAllMocks(); setLang("de");
  preview = { files: 2, bytes: 3 * 1024 ** 3, existing: 0, copy_required: false, free_bytes: 10 * 1024 ** 3, can_move: true };
  ipc.open.mockResolvedValue(target);
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "get_settings") return { ...saved(), models_dir: "/models" };
    if (name === "dialog_directory") return "/models";
    if (name === "preview_models_folder") return preview;
    if (name === "change_models_folder") return { ...saved(), models_dir: args.request.models_dir };
  });
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { this.open = false; };
});
afterEach(cleanup);

async function choose() {
  render(<QueryClientProvider client={createAppQueryClient()}><ModelsFolderSetting folder="/models" /></QueryClientProvider>);
  fireEvent.click(screen.getByRole("button", { name: "Ordner ändern …" }));
  const dialog = within(await screen.findByRole("dialog", { name: "Modellordner ändern" }));
  await dialog.findByText(target);
  return dialog;
}

it("moves the managed models into the chosen folder", async () => {
  const dialog = await choose();
  expect(ipc.invoke).toHaveBeenCalledWith("remember_folder", { path: target });
  expect(ipc.invoke).toHaveBeenCalledWith("preview_models_folder", { modelsDir: target });
  expect(dialog.getByText("Im aktuellen Ordner liegen 2 Modelldateien (3 GiB).")).toBeTruthy();
  fireEvent.click(dialog.getByRole("button", { name: "Modelle verschieben" }));
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("change_models_folder", { request: { models_dir: target, move_models: true } }));
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  expect(screen.getByText(target)).toBeTruthy();
});

it("only switches the folder when the other drive has too little space", async () => {
  preview = { ...preview, copy_required: true, free_bytes: 1024 ** 3, can_move: false, existing: 1 };
  const dialog = await choose();
  expect(dialog.getByText("Der neue Ordner liegt auf einem anderen Laufwerk. Die Dateien werden kopiert. Dort frei: 1 GiB.")).toBeTruthy();
  expect(dialog.getByText("Dort ist nicht genug Platz frei, um die Modelle zu verschieben.")).toBeTruthy();
  expect(dialog.getByText("1 Dateien gibt es im neuen Ordner schon. Sie werden nicht überschrieben.")).toBeTruthy();
  expect(dialog.getByRole<HTMLButtonElement>("button", { name: "Modelle verschieben" }).disabled).toBe(true);
  fireEvent.click(dialog.getByRole("button", { name: "Nur Ordner wechseln" }));
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("change_models_folder", { request: { models_dir: target, move_models: false } }));
});

it("shows why a change failed and keeps the dialog open", async () => {
  ipc.invoke.mockImplementation(async (name) => {
    if (name === "get_settings") return { ...saved(), models_dir: "/models" };
    if (name === "dialog_directory") return "/models";
    if (name === "preview_models_folder") return preview;
    if (name === "change_models_folder") throw "models_folder_unchanged";
  });
  const dialog = await choose();
  fireEvent.click(dialog.getByRole("button", { name: "Nur Ordner wechseln" }));
  expect(await dialog.findByRole("alert")).toHaveProperty("textContent", "Das ist bereits der Modellordner.");
});

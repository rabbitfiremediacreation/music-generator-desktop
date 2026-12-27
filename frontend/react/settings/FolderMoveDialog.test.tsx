// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../../i18n.js";
import type { FolderMovePreview } from "../../types";
import { createAppQueryClient } from "../data";
import { saved } from "../models/model-fixtures";
import { mediaMove, modelsMove } from "./folder-moves";
import { FolderMoveDialog } from "./FolderMoveDialog";

const ipc = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: ipc.invoke, convertFileSrc: (path: string) => path }));

const target = "/Volumes/Extern/models";
const onClose = vi.fn(), onChanged = vi.fn();
let preview: FolderMovePreview;
beforeEach(() => {
  vi.resetAllMocks(); setLang("de");
  preview = { files: 2, bytes: 3 * 1024 ** 3, existing: 0, copy_required: false, free_bytes: 10 * 1024 ** 3, can_move: true };
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "preview_models_folder") return preview;
    if (name === "change_models_folder") return { ...saved(), models_dir: args.request.models_dir };
  });
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { this.open = false; };
});
afterEach(cleanup);

async function open() {
  render(<QueryClientProvider client={createAppQueryClient()}><FolderMoveDialog move={modelsMove} target={target} onClose={onClose} onChanged={onChanged} /></QueryClientProvider>);
  const dialog = within(await screen.findByRole("dialog", { name: "Modelle verschieben" }));
  await dialog.findByText("Im aktuellen Ordner liegen 2 Modelldateien (3 GiB).");
  return dialog;
}

it("moves the managed models and reports the saved folder", async () => {
  const dialog = await open();
  expect(ipc.invoke).toHaveBeenCalledWith("preview_models_folder", { modelsDir: target });
  fireEvent.click(dialog.getByRole("button", { name: "Verschieben" }));
  await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
  expect(ipc.invoke).toHaveBeenCalledWith("change_models_folder", { request: { models_dir: target } });
  expect(onChanged).toHaveBeenCalledWith(target);
});

it("blocks the move when the other drive has too little space", async () => {
  preview = { ...preview, copy_required: true, free_bytes: 1024 ** 3, can_move: false, existing: 1 };
  const dialog = await open();
  expect(dialog.getByText("Der neue Ordner liegt auf einem anderen Laufwerk. Die Dateien werden kopiert. Dort frei: 1 GiB.")).toBeTruthy();
  expect(dialog.getByText("Dort ist nicht genug Platz frei, um die Modelle zu verschieben.")).toBeTruthy();
  expect(dialog.getByText("1 Dateien gibt es im neuen Ordner schon. Sie werden nicht überschrieben.")).toBeTruthy();
  expect(dialog.getByRole<HTMLButtonElement>("button", { name: "Verschieben" }).disabled).toBe(true);
});

it("shows why a move failed and keeps the dialog open", async () => {
  ipc.invoke.mockImplementation(async (name) => {
    if (name === "preview_models_folder") return preview;
    if (name === "change_models_folder") throw "models_folder_unchanged";
  });
  const dialog = await open();
  fireEvent.click(dialog.getByRole("button", { name: "Verschieben" }));
  expect(await dialog.findByRole("alert")).toHaveProperty("textContent", "Das ist bereits der Modellordner.");
  expect(onClose).not.toHaveBeenCalled();
});

it("moves tracks and Flash results back into the data folder even without files", async () => {
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "preview_media_folder") return { ...preview, files: 0, bytes: 0 };
    if (name === "change_media_folder") return { ...saved(), media_dir: args.request.media_dir || "/data" };
  });
  render(<QueryClientProvider client={createAppQueryClient()}><FolderMoveDialog move={mediaMove} target="" label="/data" onClose={onClose} onChanged={onChanged} /></QueryClientProvider>);
  const dialog = within(await screen.findByRole("dialog", { name: "Spuren und Flash-Zwischenergebnisse verschieben" }));
  expect(dialog.getByText("/data")).toBeTruthy();
  await dialog.findByText("Im aktuellen Ordner liegen noch keine Dateien. Neue kommen künftig in den gewählten Ordner.");
  expect(ipc.invoke).toHaveBeenCalledWith("preview_media_folder", { mediaDir: "" });
  fireEvent.click(dialog.getByRole("button", { name: "Verschieben" }));
  await waitFor(() => expect(onChanged).toHaveBeenCalledWith("/data"));
  expect(ipc.invoke).toHaveBeenCalledWith("change_media_folder", { request: { media_dir: "" } });
});

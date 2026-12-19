// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import { queryKeys } from "../react/data";
import type { Rendition, Song } from "../types";
import { FlashRendering } from "./FlashRendering";
import { FlashRenditions } from "./FlashRenditions";
import { FlashRerenderMenu } from "./FlashRerenderMenu";
import { flashSong, renderFlash } from "./test-support";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const rendition = (steps: number, status: Rendition["status"] = "done", error?: string): Rendition => ({ id: `r${steps}`, steps, status, error });
const song = (patch: Partial<Song> = {}) => flashSong({ ...patch, params: { ...flashSong().params, inference_steps: 16, ...patch.params } });
beforeEach(() => { setLang("de"); mocks.invoke.mockReset().mockResolvedValue(undefined); });
afterEach(cleanup);

const menu = () => screen.queryByRole<HTMLButtonElement>("button", { name: "In anderer Qualität neu rechnen" });
const options = () => screen.getAllByRole("menuitem").map(item => item.firstChild!.textContent);

it("offers the missing levels and renders the same song again", async () => {
  const view = renderFlash(<FlashRerenderMenu song={song()} onError={vi.fn()} />);
  fireEvent.click(menu()!);
  expect(options()).toEqual(["Hoch", "Extra hoch", "Ultra"]);
  fireEvent.click(screen.getByRole("menuitem", { name: /Ultra/ }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_rerender", { id: "song", steps: 100 }));
  view.update(<FlashRerenderMenu song={song({ renditions: [rendition(16), rendition(24), rendition(32, "error")] })} onError={vi.fn()} />);
  fireEvent.click(menu()!);
  expect(options()).toEqual(["Extra hoch", "Ultra"]);
  view.update(<FlashRerenderMenu song={song({ renditions: [rendition(16), rendition(24, "queued")] })} onError={vi.fn()} />);
  expect(menu()!.disabled).toBe(true);
});

it("offers no other quality where the same music cannot be repeated", () => {
  const draft = song({ result_meta: { duration: 9, flash: { draft: true } } });
  const retake = song({ params: { flash: { retake: { song_id: "older", seconds: 4 } } } });
  const full = song({ renditions: [16, 24, 32, 100].map(steps => rendition(steps)) });
  for (const item of [draft, retake, full, song({ status: "running" }), song({ audio_missing: true })]) {
    renderFlash(<FlashRerenderMenu song={item} onError={vi.fn()} />);
    expect(menu()).toBeNull();
    cleanup();
  }
});

it("switches the active version in the details and explains a failure", async () => {
  const renditions = [rendition(16), rendition(32), rendition(100, "error", "flash_out_of_memory")];
  mocks.invoke.mockResolvedValue(song({ file: "r32.wav" }));
  const view = renderFlash(<FlashRenditions song={song({ renditions })} />);
  expect(screen.getByRole<HTMLInputElement>("radio", { name: "Standard" }).checked).toBe(true);
  expect(screen.queryByRole("radio", { name: "Ultra" })).toBeNull();
  expect(screen.getByText(/Qualität „Ultra“ ist fehlgeschlagen/)).toBeTruthy();
  fireEvent.click(screen.getByRole("radio", { name: "Extra hoch" }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_select_quality", { id: "song", steps: 32 }));
  view.update(<FlashRenditions song={song({ renditions: [rendition(16)] })} />);
  expect(screen.queryByRole("radio")).toBeNull();
});

it("shows progress, keeps the ultra animation for the ultra level and can be cancelled", async () => {
  const view = renderFlash(<FlashRendering rendition={rendition(100, "running")} />);
  const stage = () => view.container.querySelector<HTMLElement>(".render-stage")!;
  expect(stage().dataset.ultra).toBe("true");
  act(() => { view.client.setQueryData(queryKeys.progress, { r100: { job_id: "r100", sequence: 1, overall_percent: 42, phase: "generation", elapsed_seconds: 9 } }); });
  await waitFor(() => expect(stage().style.getPropertyValue("--done")).toBe("42%"));
  fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_cancel_rerender", { id: "r100" }));
  view.update(<FlashRendering rendition={rendition(24, "queued")} />);
  expect(stage().dataset.ultra).toBeUndefined();
  expect(stage().dataset.waiting).toBe("true");
});

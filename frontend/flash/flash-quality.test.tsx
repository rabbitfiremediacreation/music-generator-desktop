// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import { queryKeys } from "../react/data";
import type { Rendition, Song } from "../types";
import { FlashRendering } from "./FlashRendering";
import { FlashRenditions } from "./FlashRenditions";
import { FlashRerenderMenu } from "./FlashRerenderMenu";
import { RenditionSlider } from "./RenditionSlider";
import { flashSong, renderFlash } from "./test-support";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const rendition = (steps: number, status: Rendition["status"] = "done", error?: string): Rendition => ({ id: `r${steps}`, steps, status, error });
const song = (patch: Partial<Song> = {}) => flashSong({ ...patch, params: { ...flashSong().params, inference_steps: 16, ...patch.params } });
beforeEach(() => { setLang("de"); mocks.invoke.mockReset().mockResolvedValue(undefined); });
afterEach(cleanup);

const menu = () => screen.queryByRole<HTMLButtonElement>("button", { name: "In anderer Qualität neu rechnen" });
const options = () => screen.getAllByRole("menuitem").map(item => item.dataset.level);

it("offers the missing levels and renders the same song again", async () => {
  const view = renderFlash(<FlashRerenderMenu song={song()} onError={vi.fn()} />);
  fireEvent.click(menu()!);
  expect(options()).toEqual(["high", "very_high", "ultra"]);
  fireEvent.click(screen.getByRole("menuitem", { name: "Ultra 100 Iterationen" }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_rerender", { id: "song", steps: 100 }));
  view.update(<FlashRerenderMenu song={song({ renditions: [rendition(16), rendition(24), rendition(32, "error")] })} onError={vi.fn()} />);
  fireEvent.click(menu()!);
  expect(options()).toEqual(["very_high", "ultra"]);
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
  const slider = screen.getByRole<HTMLInputElement>("slider", { name: "Qualität" });
  expect(slider.getAttribute("aria-valuetext")).toBe("Standard");
  expect(slider.max).toBe("1");
  expect(screen.getByText(/Qualität „Ultra“ ist fehlgeschlagen/)).toBeTruthy();
  fireEvent.change(slider, { target: { value: "1" } });
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_select_quality", { id: "song", steps: 32 }));
  view.update(<FlashRenditions song={song({ renditions: [rendition(16)] })} />);
  expect(screen.queryByRole("slider")).toBeNull();
});

it("previews a drag, commits only on release and reserves the particles for Ultra", () => {
  const onSelect = vi.fn();
  renderFlash(<RenditionSlider levels={[8, 24, 100]} value={8} busy={false} onSelect={onSelect} />);
  const slider = screen.getByRole<HTMLInputElement>("slider", { name: "Qualität" });
  slider.setPointerCapture = vi.fn();
  fireEvent.pointerDown(slider, { pointerId: 1 });
  fireEvent.change(slider, { target: { value: "1" } });
  expect(slider.getAttribute("aria-valuetext")).toBe("Hoch");
  expect(slider.closest("[data-ultra]")).toBeNull();
  fireEvent.change(slider, { target: { value: "2" } });
  expect(slider.getAttribute("aria-valuetext")).toBe("Ultra");
  expect(slider.closest("[data-ultra]")).toBeTruthy();
  expect(onSelect).not.toHaveBeenCalled();
  fireEvent.pointerUp(slider, { pointerId: 1 });
  expect(onSelect).toHaveBeenCalledExactlyOnceWith(100);
});

it("shows progress, keeps the ultra animation for the ultra level and can be cancelled", async () => {
  const view = renderFlash(<FlashRendering rendition={rendition(100, "running")} />);
  const stage = () => view.container.querySelector<HTMLElement>(".render-stage")!;
  expect(stage().dataset.ultra).toBe("true");
  act(() => { view.client.setQueryData(queryKeys.progress, { r100: { job_id: "r100", sequence: 1, overall_percent: 42, phase: "generation", elapsed_seconds: 9 } }); });
  await waitFor(() => expect(stage().style.getPropertyValue("--done")).toBe("42%"));
  expect(screen.getByRole("progressbar").getAttribute("aria-valuenow")).toBe("42");
  expect(screen.getByText(/≈ 42%/)).toBeTruthy();
  // Without a remaining time the stage and its running clock show that the work goes on.
  expect(screen.getByText("Musik wird generiert · 0:09")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_cancel_rerender", { id: "r100" }));
  view.update(<FlashRendering rendition={rendition(24, "queued")} />);
  expect(stage().dataset.ultra).toBeUndefined();
  expect(stage().dataset.waiting).toBe("true");
});

it.each([
  ["midpoint", [8, 16, 24, 32, 100]],
  ["euler", [16, 32, 48, 64, 100]],
  ["ab3", [15, 31, 47, 63, 100]],
] as const)("uses the %s steps for the selected quality and meter", (sampler, steps) => {
  const view = renderFlash(<></>);
  const names = ["Schnell", "Standard", "Hoch", "Extra hoch", "Ultra"];
  const renditions = steps.map(value => ({ ...rendition(value), sampler }));
  steps.forEach((value, index) => {
    view.update(<FlashRenditions song={song({ params: { inference_steps: value, flash: { sampler } }, renditions })} />);
    const slider = screen.getByRole<HTMLInputElement>("slider", { name: "Qualität" });
    expect(slider.getAttribute("aria-valuetext")).toBe(names[index]);
    expect(slider.valueAsNumber).toBe(index);
    expect(Boolean(slider.closest("[data-ultra]"))).toBe(index === steps.length - 1);
    expect(view.container.querySelectorAll('.rendition-level rect[opacity="1"]')).toHaveLength(index + 1);
  });
});

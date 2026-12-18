// @vitest-environment happy-dom
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, expect, it, vi } from "vitest";
import { backend } from "../../backend";
import { setLang } from "../../i18n.js";
import type { ModelCatalog, MusicSuggestion } from "../../types";
import { I18nProvider } from "../i18n";
import { SceneMusic } from "./SceneMusic";
import * as images from "./scene-images";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

function mount(enabled: boolean) {
  setLang("de");
  const client = new QueryClient();
  vi.spyOn(backend, "modelCatalog").mockResolvedValue({
    vision_model: { enabled, verified: enabled, runtime_available: true, download_bytes: 1500, estimated_bytes: 1500 },
    free_bytes: null,
  } as ModelCatalog);
  render(<QueryClientProvider client={client}><I18nProvider>
    <SceneMusic duration={20} disabled={false} onApply={vi.fn()} />
  </I18nProvider></QueryClientProvider>);
  return userEvent.setup();
}

it("ignores a successful response that arrives after cancelling the same analysis", async () => {
  const user = mount(true);
  vi.spyOn(images, "prepareFrame").mockResolvedValue("AAAA");
  let finish!: (value: { suggestions: MusicSuggestion[] }) => void;
  const suggest = vi.spyOn(backend, "suggestMusicFromImages").mockReturnValue(new Promise(resolve => { finish = resolve; }));
  const cancel = vi.spyOn(backend, "cancelImageAnalysis").mockResolvedValue(undefined);
  await user.click(screen.getByText("Musik aus Bildern"));
  await user.upload(await screen.findByLabelText("Bilder auswählen"), new File(["photo"], "a.png", { type: "image/png" }));
  await user.click(await screen.findByText("Musik vorschlagen"));
  await user.click(await screen.findByText("Abbrechen"));
  expect(cancel).toHaveBeenCalledWith(suggest.mock.calls[0][2]);
  await act(async () => finish({ suggestions: [{ style: "jazz", prompt: "Late idea", bpm: 115, timesignature: "4" }] }));
  expect(screen.queryByText("Late idea")).toBeNull();
  await waitFor(() => expect(screen.getByText("Musik vorschlagen")).toBeTruthy());
});

it("only offers installation until the user has enabled local analysis", async () => {
  const install = vi.spyOn(backend, "downloadVisionModel").mockResolvedValue(undefined);
  const suggest = vi.spyOn(backend, "suggestMusicFromImages");
  const user = mount(false);
  expect(backend.modelCatalog).not.toHaveBeenCalled();
  await user.click(screen.getByText("Musik aus Bildern"));
  const button = await screen.findByText("Installieren und aktivieren");
  expect(screen.queryByLabelText("Bilder auswählen")).toBeNull();
  expect(install).not.toHaveBeenCalled();
  expect(suggest).not.toHaveBeenCalled();
  await user.click(button);
  await waitFor(() => expect(install).toHaveBeenCalledOnce());
});

it("clears the stills and cancels the pending analysis on close", async () => {
  vi.stubGlobal("crypto", { getRandomValues: crypto.getRandomValues.bind(crypto) });
  const user = mount(true);
  vi.spyOn(images, "prepareFrame").mockResolvedValue("AAAA");
  const suggest = vi.spyOn(backend, "suggestMusicFromImages").mockReturnValue(new Promise(() => {}));
  const cancel = vi.spyOn(backend, "cancelImageAnalysis").mockResolvedValue(undefined);
  const open = screen.getByText("Musik aus Bildern");
  await user.click(open);
  await user.upload(await screen.findByLabelText("Bilder auswählen"), new File(["photo"], "a.png", { type: "image/png" }));
  await user.click(await screen.findByText("Musik vorschlagen"));
  await user.click(open);
  expect(cancel).toHaveBeenCalledWith(suggest.mock.calls[0][2]);
  await user.click(open);
  expect(screen.queryByRole("img")).toBeNull();
  expect(screen.queryByText("Musik vorschlagen")).toBeNull();
});

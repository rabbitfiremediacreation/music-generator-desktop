// @vitest-environment happy-dom
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, expect, it, vi } from "vitest";
import { backend } from "../../backend";
import { setLang } from "../../i18n.js";
import type { ModelCatalog, MusicSuggestion, VisionModel } from "../../types";
import { I18nProvider } from "../i18n";
import { SceneMusic } from "./SceneMusic";
import { SceneMusicToggle } from "./SceneMusicToggle";
import * as images from "./scene-images";
import { useSceneMusic } from "./useSceneMusic";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

function Scene({ profile = "a", supported = true }: { profile?: string; supported?: boolean }) {
  const scene = useSceneMusic(profile, supported);
  return <>
    {scene.available && <SceneMusicToggle panelId="scene" open={scene.open} onToggle={scene.toggle} />}
    {scene.open && <SceneMusic id="scene" duration={20} disabled={false} onApply={vi.fn()} />}
  </>;
}

function mount(status: Partial<VisionModel> = {}) {
  setLang("de");
  const client = new QueryClient();
  const catalog = vi.spyOn(backend, "modelCatalog").mockResolvedValue({
    vision_model: { enabled: true, verified: true, runtime_available: true, ...status },
  } as ModelCatalog);
  const view = (props: Parameters<typeof Scene>[0] = {}) =>
    <QueryClientProvider client={client}><I18nProvider><Scene {...props} /></I18nProvider></QueryClientProvider>;
  const { rerender } = render(view());
  return { user: userEvent.setup(), client, catalog, changeProps: (props: Parameters<typeof Scene>[0]) => rerender(view(props)) };
}

it("ignores a successful response that arrives after cancelling the same analysis", async () => {
  const { user } = mount();
  vi.spyOn(images, "prepareFrame").mockResolvedValue("AAAA");
  let finish!: (value: { suggestions: MusicSuggestion[] }) => void;
  const suggest = vi.spyOn(backend, "suggestMusicFromImages").mockReturnValue(new Promise(resolve => { finish = resolve; }));
  const cancel = vi.spyOn(backend, "cancelImageAnalysis").mockResolvedValue(undefined);
  await user.click(await screen.findByText("Musik aus Bildern"));
  await user.upload(await screen.findByLabelText("Bilder auswählen"), new File(["photo"], "a.png", { type: "image/png" }));
  await user.click(await screen.findByText("Musik vorschlagen"));
  await user.click(await screen.findByText("Abbrechen"));
  expect(cancel).toHaveBeenCalledWith(suggest.mock.calls[0][2]);
  await act(async () => finish({ suggestions: [{ style: "jazz", prompt: "Late idea", bpm: 115, timesignature: "4" }] }));
  expect(screen.queryByText("Late idea")).toBeNull();
  await waitFor(() => expect(screen.getByText("Musik vorschlagen")).toBeTruthy());
});

it.each([
  ["is not installed", { enabled: false, verified: false }],
  ["is switched off", { enabled: false }],
  ["has no local helper", { runtime_available: false }],
])("stays hidden while the image model %s", async (_, status) => {
  const { client, catalog } = mount(status);
  await waitFor(() => expect(client.getQueryState(["models", "catalog"])?.status).toBe("success"));
  expect(catalog).toHaveBeenCalledOnce();
  expect(screen.queryByText("Musik aus Bildern")).toBeNull();
});

it("appears after installing the image model and disappears with its open panel after switching it off", async () => {
  const { user, client, catalog } = mount({ enabled: false, verified: false });
  await waitFor(() => expect(client.getQueryState(["models", "catalog"])?.status).toBe("success"));
  const refresh = (enabled: boolean) => {
    catalog.mockResolvedValue({ vision_model: { enabled, verified: true, runtime_available: true } } as ModelCatalog);
    return act(() => client.invalidateQueries({ queryKey: ["models"] }));
  };
  await refresh(true);
  await user.click(await screen.findByText("Musik aus Bildern"));
  expect(screen.getByLabelText("Bilder auswählen")).toBeTruthy();
  await refresh(false);
  await waitFor(() => expect(screen.queryByText("Musik aus Bildern")).toBeNull());
  expect(screen.queryByLabelText("Bilder auswählen")).toBeNull();
});

it("closes when the music profile changes and hides for unsupported profiles", async () => {
  const { user, changeProps } = mount();
  await user.click(await screen.findByText("Musik aus Bildern"));
  changeProps({ profile: "b" });
  expect(screen.getByRole("button", { name: "Musik aus Bildern" }).getAttribute("aria-expanded")).toBe("false");
  expect(screen.queryByLabelText("Bilder auswählen")).toBeNull();
  changeProps({ profile: "b", supported: false });
  expect(screen.queryByText("Musik aus Bildern")).toBeNull();
});

it("clears the stills and cancels the pending analysis on close", async () => {
  vi.stubGlobal("crypto", { getRandomValues: crypto.getRandomValues.bind(crypto) });
  const { user } = mount();
  vi.spyOn(images, "prepareFrame").mockResolvedValue("AAAA");
  const suggest = vi.spyOn(backend, "suggestMusicFromImages").mockReturnValue(new Promise(() => {}));
  const cancel = vi.spyOn(backend, "cancelImageAnalysis").mockResolvedValue(undefined);
  const open = await screen.findByText("Musik aus Bildern");
  await user.click(open);
  await user.upload(await screen.findByLabelText("Bilder auswählen"), new File(["photo"], "a.png", { type: "image/png" }));
  await user.click(await screen.findByText("Musik vorschlagen"));
  await user.click(open);
  expect(cancel).toHaveBeenCalledWith(suggest.mock.calls[0][2]);
  await user.click(open);
  expect(screen.queryByRole("img")).toBeNull();
  expect(screen.queryByText("Musik vorschlagen")).toBeNull();
});

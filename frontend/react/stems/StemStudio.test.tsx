// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { setLang } from "../../i18n.js";
import { I18nProvider } from "../i18n";
import { PlayerProvider } from "../player";
import { StemStudio } from "./StemStudio";

const invoke = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock("@tauri-apps/api/core", () => ({ invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));

afterEach(() => { cleanup(); setLang("en"); });

/** Renders the stem separation dialog with the providers it needs. */
function renderStudio(close: () => void) {
  render(<QueryClientProvider client={new QueryClient()}><I18nProvider><PlayerProvider>
    <StemStudio request={{}} open close={close} onMixer={vi.fn()} onOpenEngines={vi.fn()} onOpenModels={vi.fn()} />
  </PlayerProvider></I18nProvider></QueryClientProvider>);
}

// Regression for issue #179: build 251 showed the raw key "close" in the German dialog.
it("labels the German separation dialog's close button in German", () => {
  setLang("de");
  const close = vi.fn();
  renderStudio(close);
  const dialog = within(screen.getByRole("dialog", { name: "Stem-Separation" }));
  expect(dialog.queryByRole("button", { name: /^close$/i })).toBeNull();
  fireEvent.click(dialog.getByRole("button", { name: "Schließen" }));
  expect(close).toHaveBeenCalledOnce();
});

// @vitest-environment happy-dom
import { cleanup, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { renderFlash } from "../../flash/test-support";
import { setLang } from "../../i18n.js";
import type { LoraAdapter, ModelCatalog } from "../../types";
import { LoraFields } from "./LoraFields";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const selection = { provider: "stable-audio-3", synthesis: "stable-audio-3-small-music-f16", language: "" };
const trained: LoraAdapter = {
  id: "ab12".repeat(16), source: { repository: "Küstennacht · 250", revision: "ab12".repeat(16), directory: "", local: true },
  license: "Stability AI Community License", base: "stable-audio-3-small-music", base_revision: null, bytes: 1024, verified: true,
  trained: { trainer: "stable-audio-3", step: 250, rank: 16, alpha: 16, trigger: "copperwave" },
};
const show = (adapter: LoraAdapter) => {
  mocks.invoke.mockResolvedValue({ loras: [adapter], models: [], expert_mode: false } as unknown as ModelCatalog);
  renderFlash(<LoraFields selection={selection} value={{ id: adapter.id, scale: 1 }} onChange={vi.fn()} />);
};

beforeEach(() => setLang("de"));
afterEach(cleanup);

it("offers an adapter of an own training by its name and mentions the trigger word only as a hint", async () => {
  show(trained);
  expect(await screen.findByRole("option", { name: "Küstennacht · 250" })).toBeTruthy();
  expect(screen.getByText(/Kleinere Werte schwächen ihn ab/).textContent).toContain("„copperwave“. Der Stil wirkt auch ohne dieses Wort.");
});

it("adds nothing for other adapters or without a trigger word", async () => {
  show({ ...trained, trained: { ...trained.trained!, trigger: null } });
  expect((await screen.findByText(/Kleinere Werte/)).textContent).not.toContain("Triggerwort");
  cleanup();
  show({ ...trained, trained: undefined });
  await screen.findByRole("option", { name: "Küstennacht · 250" });
  expect(screen.queryByText(/Kleinere Werte/)).toBeNull();
});

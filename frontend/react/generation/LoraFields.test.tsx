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

const formatNote = /wirkt die LoRA schwächer/;
/** Renders the fields for a sound model from the catalog and waits until they are ready. */
const showFormat = async ({ provider, family, precision, chosen = true }: {
  provider: string; family: string; precision: string; chosen?: boolean;
}) => {
  const file = `${family}-${precision}.gguf`;
  const adapter = { ...trained, trained: undefined, base: provider === "yue2" ? "YuE2-3B" : family };
  mocks.invoke.mockResolvedValue({
    loras: [adapter], models: [{ file, provider, family, precision, role: "synthesis" }], expert_mode: false,
  } as unknown as ModelCatalog);
  renderFlash(<LoraFields selection={{ provider, synthesis: file, language: "" }}
    value={chosen ? { id: adapter.id, scale: 1 } : undefined} onChange={vi.fn()} />);
  await screen.findByRole("option", { name: "Küstennacht · 250" });
};

it.each(["acestep-v15-sft", "acestep-v15-xl-sft"].flatMap(family => ["Q4_K_M", "Q5_K_M", "Q6_K"].map(precision => [family, precision])))(
  "says that a LoRA is weaker and slower with %s in %s", async (family, precision) => {
    await showFormat({ provider: "ace-step", family, precision });
    expect(screen.getByText(formatNote).textContent)
      .toBe(`Im Format ${precision} wirkt die LoRA schwächer und jeder Song dauert länger. Besser geeignet sind Q8_0 und BF16.`);
  });

it("says the same in English", async () => {
  setLang("en");
  await showFormat({ provider: "ace-step", family: "acestep-v15-sft", precision: "Q4_K_M" });
  expect(screen.getByText("In the Q4_K_M format, the LoRA has a weaker effect and each song takes longer. Q8_0 and BF16 work better.")).toBeTruthy();
});

it.each([
  ["Q8_0", { provider: "ace-step", family: "acestep-v15-sft", precision: "Q8_0" }],
  ["BF16", { provider: "ace-step", family: "acestep-v15-sft", precision: "BF16" }],
  ["no selected LoRA", { provider: "ace-step", family: "acestep-v15-sft", precision: "Q4_K_M", chosen: false }],
  ["another model family", { provider: "yue2", family: "YuE2-3B", precision: "Q4_K_M" }],
])("stays silent about the format with %s", async (_, model) => {
  await showFormat(model);
  expect(screen.queryByText(formatNote)).toBeNull();
});

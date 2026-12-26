// @vitest-environment happy-dom
import { beforeEach, expect, it } from "vitest";
import catalog from "../models/catalog.json";
import { I18N, setLang, t } from "./i18n.js";
import { LANGS } from "./locales";
import { modelPurpose, modelPurposes, providerPurposes, recommendationReason } from "./model-guidance";
import { modelGuidanceTranslations } from "./model-guidance-i18n";
import "./react/i18n";
import { setupFixture } from "./react/setup/fixtures";
import type { Bootstrap, CatalogProfile } from "./types";

const GIB = 1024 ** 3;
const bytes = (value: number) => `${Math.round(value / GIB)} GiB`;
const computer = (changes: Partial<Bootstrap["hardware"]>): Bootstrap["hardware"] => ({ ...setupFixture.hardware, cpu_only: false, ...changes });
const mac = computer({ platform: "macos", ram_bytes: 16 * GIB, gpu: "Apple M2" });
const nvidia = computer({ platform: "windows", ram_bytes: 32 * GIB, gpu: "NVIDIA GeForce RTX 4060", vram_bytes: 8188 * 1024 ** 2 });
const integrated = computer({ platform: "windows", ram_bytes: 32 * GIB, gpu: "AMD Radeon 780M", integrated_gpu: true });
const intelMac = computer({ platform: "macos", ram_bytes: 32 * GIB, gpu: "CPU", cpu_only: true, vram_bytes: 8 * GIB });
const findProfile = (synthesis: string) => catalog.profiles.find(item => item.selection.synthesis === synthesis) as unknown as CatalogProfile;

beforeEach(() => setLang("en"));

it("knows the purpose of every provider in the catalog", () => {
  expect(Object.keys(providerPurposes).sort()).toEqual(catalog.providers.map(provider => provider.id).sort());
});

it.each([
  ["ace-step", "acestep-v15-sft-Q8_0.gguf", "song"],
  ["stable-audio-3", "stable-audio-3-small-music-q8_0", "instrumental"],
  ["stable-audio-3", "stable-audio-3-small-sfx-q8_0", "sfx"],
  ["text2midi", "text2midi", "midi"],
])("describes %s %s as %s", (provider, synthesis, purpose) => {
  expect(modelPurpose({ provider, synthesis })).toBe(purpose);
});

it("requires a music model only", () => {
  const needed = Object.entries(modelPurposes).filter(([, { need }]) => need === "one").map(([purpose]) => purpose);
  expect(needed).toEqual(["song", "instrumental"]);
});

it.each([
  ["Apple Silicon", mac, "Fits your RAM (16 GiB)."],
  ["Windows with NVIDIA", nvidia, "Fits your graphics memory (8 GiB) and RAM (32 GiB)."],
  ["integrated graphics", integrated, modelGuidanceTranslations.en.recommended_smallest],
  ["an Intel Mac", intelMac, modelGuidanceTranslations.en.recommended_smallest],
])("explains the ACE-Step recommendation on %s", (_, hardware, reason) => {
  expect(recommendationReason(hardware, t, bytes)).toBe(reason);
});

it("names graphics memory only for profiles that need it", () => {
  expect(recommendationReason(nvidia, t, bytes, findProfile("yue2/YuE2-3B-Q8_0.gguf"))).toBe("Fits your graphics memory (8 GiB) and RAM (32 GiB).");
  expect(recommendationReason(nvidia, t, bytes, findProfile("text2midi"))).toBe("Fits your RAM (32 GiB).");
  expect(recommendationReason(integrated, t, bytes, findProfile("text2midi"))).toBe("Fits your RAM (32 GiB).");
});

it("translates purposes and reasons into every interface language", () => {
  expect(Object.keys(modelGuidanceTranslations).sort()).toEqual(Object.keys(LANGS).sort());
  for (const language of Object.keys(LANGS) as (keyof typeof LANGS)[]) {
    const messages = I18N[language] as Record<string, unknown>;
    for (const { label, hint } of Object.values(modelPurposes)) for (const key of [label, hint]) expect(messages[key], `${language}:${key}`).toBeTruthy();
    expect(modelGuidanceTranslations[language].recommended_for_vram("8 GiB", "32 GiB")).toMatch(/8 GiB.*32 GiB/);
  }
});

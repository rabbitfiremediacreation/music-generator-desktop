import { expect, it } from "vitest";
import { creatorOptions, profileKey } from "./creator-models";
import { catalogFixture, catalogWithAudioCraft, catalogWithFlash, catalogWithNativeProfiles, catalogWithText2midi, turbo, xl } from "./react/models/model-fixtures";
import { standard } from "./react/setup/fixtures";
import type { ModelCatalog } from "./types";

const ace = (label: string) => `ACE-Step 1.5 · ${label}`;

function installAll(catalog: ModelCatalog): ModelCatalog {
  for (const model of catalog.models) model.present = model.verified = true;
  return catalog;
}

it("offers installed recommendations as ACE-Step Standard and XL in Simple Mode", () => {
  const catalog = { ...catalogFixture, expert_mode: false };
  expect(creatorOptions(catalog, standard).map(option => option.label)).toEqual([ace("Standard"), ace("XL")]);
  expect(creatorOptions(catalog, turbo).map(option => option.value)).not.toContain(profileKey(turbo));
});

it("offers verified expert models even after switching away from them", () => {
  const options = creatorOptions(catalogFixture, standard);
  expect(options.find(option => option.value === profileKey(turbo))?.label).toMatch(/^ACE-Step 1\.5 · turbo/);
});

it("names the model family when the profile name does not already start with it", () => {
  const labels = creatorOptions(installAll(catalogWithAudioCraft(true)), standard).map(option => option.label);
  expect(labels).toContain("AudioCraft · MusicGen Small · CC BY-NC 4.0");
});

it("does not repeat a family that the profile name already starts with", () => {
  const catalog = installAll(catalogWithNativeProfiles());
  for (const profile of catalog.profiles!) { profile.available = true; profile.platforms = []; }
  const labels = creatorOptions(catalog, standard).map(option => option.label);
  expect(labels).toEqual(expect.arrayContaining(["HeartMuLa 3B · Q8_0", "HeartMuLa 3B Happy New Year · Q8_0", "YuE2 3B · BF16"]));
});

it("marks only open native engines as ONE", () => {
  const labels = creatorOptions(installAll(catalogWithFlash(null)), standard).map(option => option.label).filter(label => label.includes("Flash"));
  expect(labels).toEqual(["ACE Music v1 Flash · MLX 4-bit", "ACE Music v1 Flash · MLX 8-bit",
    "ACE Music v1 Flash · Native MLX · ONE · MLX 4-bit", "ACE Music v1 Flash · Native MLX · ONE · MLX 8-bit"]);
});

it("hides missing downloads, unverified weights, incomplete profiles and an absent ACE-Step engine", () => {
  const catalog = structuredClone(catalogFixture);
  catalog.expert_mode = false;
  const xlWeight = catalog.models.find(model => model.file === xl.synthesis)!;
  xlWeight.present = false;
  xlWeight.partial_bytes = 100;
  expect(creatorOptions(catalog, xl).map(option => option.label)).toEqual([ace("Standard")]);
  xlWeight.present = true;
  xlWeight.verified = false;
  expect(creatorOptions(catalog, xl).map(option => option.label)).toEqual([ace("Standard")]);
  const dependency = catalog.models.find(model => model.role === "dependency")!;
  dependency.verified = false;
  expect(creatorOptions(catalog, standard)).toEqual([]);
  dependency.verified = true;
  catalog.ace_step_available = false;
  expect(creatorOptions(catalog, standard)).toEqual([]);
});

it("requires all native profile files and an available runtime", () => {
  const catalog = catalogWithText2midi(true);
  catalog.expert_mode = false;
  const midi = catalog.profiles![0];
  const files = catalog.models.filter(model => midi.files.includes(model.file));
  expect(creatorOptions(catalog, midi.selection).map(option => option.label)).toEqual([ace("Standard"), ace("XL")]);
  for (const file of files) file.present = file.verified = true;
  expect(creatorOptions(catalog, standard).map(option => option.label)).toEqual([ace("Standard"), ace("XL"), "Text2midi"]);
  midi.available = false;
  expect(creatorOptions(catalog, midi.selection).map(option => option.label)).toEqual([ace("Standard"), ace("XL")]);
});

import { expect, it } from "vitest";
import { catalogFixture, catalogWithFlash, catalogWithMagenta, catalogWithStableAudio, catalogWithText2midi, xl } from "../react/models/model-fixtures";
import { standard } from "../react/setup/fixtures";
import type { ModelCatalog } from "../types";
import { bestModel, easyModels, spaceLow } from "./models";

const GIB = 1024 ** 3;
const profileSelections = (catalog: ModelCatalog) => catalog.profiles!.map(profile => profile.selection);

it("preselects the largest ACE-Step model recommended for the hardware", () => {
  const models = easyModels(catalogFixture, [standard, xl]);
  expect(models.map(model => model.selection)).toEqual([standard, xl]);
  expect(bestModel(models)?.selection).toEqual(xl);
});

it("keeps ACE-Step preselected while Flash stays selectable", () => {
  const catalog = catalogWithFlash();
  const models = easyModels(catalog, [standard, ...profileSelections(catalog)]);
  expect(bestModel(models)?.selection).toEqual(standard);
  expect(models.some(model => model.selection.provider === "ace-music-flash" && !model.ready)).toBe(true);
});

it("lists several variants of one model once", () => {
  const catalog = catalogWithFlash();
  const models = easyModels(catalog, profileSelections(catalog));
  const names = models.map(model => model.metadata?.name);
  expect(new Set(names).size).toBe(names.length);
});

it("leaves out models that do not turn a prompt into a song", () => {
  const catalog = catalogWithText2midi(true);
  expect(easyModels(catalog, profileSelections(catalog))).toEqual([]);
});

it("never offers the widened sound effects model as a song model", () => {
  const catalog = catalogWithStableAudio(true);
  catalog.profiles = catalog.profiles!.map(profile => ({ ...profile, acquisition: "download", capabilities: profile.selection.synthesis.includes("small-sfx")
    ? { ...profile.capabilities, min_duration: 1, max_duration: 60, sound_effects: true } : profile.capabilities }));
  const offered = easyModels(catalog, profileSelections(catalog)).map(model => model.selection.synthesis);
  expect(offered.length).toBeGreaterThan(0);
  expect(offered.filter(synthesis => synthesis.includes("small-sfx"))).toEqual([]);
});

it("reports the engine package a recommended model still needs", () => {
  const catalog = catalogWithMagenta(true);
  catalog.profiles = catalog.profiles!.map(profile => ({ ...profile, engine_installed: false, engine_package: "magenta" }));
  const [model] = easyModels(catalog, [catalog.profiles[0].selection]);
  expect(model.engine).toEqual({ id: "magenta" });
  expect(model.ready).toBe(false);
});

it("keeps a reserve when it checks the free space", () => {
  expect(spaceLow(10 * GIB, 10 * GIB)).toBe(true);
  expect(spaceLow(10 * GIB, 11 * GIB)).toBe(false);
  expect(spaceLow(10 * GIB, null)).toBe(false);
  expect(spaceLow(0, 0)).toBe(false);
});

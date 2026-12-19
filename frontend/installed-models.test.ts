import { expect, it } from "vitest";
import { installedModels, installedSelection } from "./installed-models";
import { catalogFixture, catalogWithAudioCraft, catalogWithFlash, catalogWithNativeProfiles, turbo, xl } from "./react/models/model-fixtures";
import { standard } from "./react/setup/fixtures";
import type { ModelCatalog } from "./types";

const bytes = (catalog: ModelCatalog, files: string[]) =>
  catalog.models.filter(model => files.includes(model.file)).reduce((total, model) => total + model.estimated_bytes, 0);

const files = (catalog: ModelCatalog, synthesis: string) =>
  catalog.profiles!.find(({ selection }) => selection.synthesis === synthesis)!.files;

/** The inventory with nothing but `installed` on disk. */
function inventory(catalog: ModelCatalog, installed: string[]) {
  catalog.models = catalog.models.map(model => ({ ...model, present: installed.includes(model.file), verified: installed.includes(model.file) }));
  return installedModels(catalog, "music");
}

it("lists verified and unverified local files but excludes partial downloads", () => {
  const catalog = structuredClone(catalogFixture);
  catalog.models = catalog.models.map(model => ({ ...model, verified: model.file === standard.synthesis, present: model.file === standard.synthesis || model.file === standard.language, partial_bytes: 100 }));
  catalog.title_model = { ...catalog.title_model, verified: false, present: false };
  const synthesis = catalog.models.find(model => model.file === standard.synthesis)!;
  const language = catalog.models.find(model => model.file === standard.language)!;
  const music = installedModels(catalog, "music");
  expect(music.rows.map(model => model.file)).toEqual([synthesis.file]);
  expect(music.totalBytes).toBe(synthesis.estimated_bytes);
  expect(installedModels(catalog, "text").rows.map(model => model.file)).toEqual([language.file]);
  catalog.title_model.present = true;
  const text = installedModels(catalog, "text");
  expect(text.rows.map(model => model.file)).toEqual([language.file, catalog.title_model.file]);
  expect(text.rows.at(-1)?.role).toBe("title");
  expect(text.totalBytes).toBe(language.estimated_bytes + catalog.title_model.estimated_bytes);
});

it("offers cached activation only when the entire permitted profile is verified and fits RAM", () => {
  const catalog = structuredClone(catalogFixture); catalog.hardware.ram_bytes = 64 * 1024 ** 3;
  expect(installedSelection(catalog, xl.synthesis, standard)).toEqual(xl);
  catalog.models.find(model => model.role === "dependency")!.verified = false;
  expect(installedSelection(catalog, xl.synthesis, standard)).toBeUndefined();
  catalog.models.forEach(model => { model.verified = true; });
  catalog.hardware.ram_bytes = 1;
  expect(installedSelection(catalog, xl.synthesis, standard)).toBeUndefined();
});

it("uses the recommended language pairing in basic mode and rejects advanced or non-synthesis entries", () => {
  const catalog = structuredClone(catalogFixture); catalog.hardware.ram_bytes = 64 * 1024 ** 3; catalog.expert_mode = false;
  const recommended = { ...xl, language: "acestep-5Hz-lm-4B-Q8_0.gguf" };
  catalog.recommended_profiles = [standard, recommended];
  expect(installedSelection(catalog, xl.synthesis, standard)).toEqual(recommended);
  expect(installedSelection(catalog, turbo.synthesis, standard)).toBeUndefined();
  expect(installedSelection(catalog, standard.language, standard)).toBeUndefined();
});

it("lists the weights both Flash engines use once per quantization", () => {
  const catalog = catalogWithFlash();
  const four = files(catalog, "ace-music-flash-mlx-4bit"), eight = files(catalog, "ace-music-flash-mlx-8bit");
  const { rows, totalBytes } = inventory(catalog, [...four, ...eight]);
  expect(rows.map(({ profile, precision, estimated_bytes, complete, verified }) => [profile?.name, precision, estimated_bytes, complete, verified])).toEqual([
    ["ACE Music v1 Flash", "MLX 4-bit", bytes(catalog, four), true, true],
    ["ACE Music v1 Flash", "MLX 8-bit", bytes(catalog, eight), true, true],
  ]);
  expect(rows[1].profiles?.map(({ selection }) => selection.synthesis)).toEqual(["ace-music-flash-mlx-8bit", "ace-music-flash-native-8bit"]);
  expect(totalBytes).toBe(bytes(catalog, [...four, ...eight]));
});

it("keeps unfinished Flash downloads and shared leftovers in one row", () => {
  const catalog = catalogWithFlash();
  const eight = files(catalog, "ace-music-flash-mlx-8bit");
  const unfinished = eight.filter(file => !file.includes("/drafter/"));
  const partial = inventory(catalog, unfinished).rows;
  expect(partial.map(row => [row.precision, row.complete, row.estimated_bytes])).toEqual([["MLX 8-bit", false, bytes(catalog, unfinished)]]);

  const shared = eight.filter(file => !file.includes("/lm-mlx-8bit/"));
  const { rows, totalBytes } = inventory(catalog, shared);
  expect(rows.map(row => [row.profile?.name, row.role, row.precision, row.complete])).toEqual([["ACE Music v1 Flash", "weights", "", false]]);
  expect(shared.every(file => rows[0].profile!.files.includes(file))).toBe(true);
  expect(rows[0].estimated_bytes).toBe(bytes(catalog, shared));
  expect(totalBytes).toBe(bytes(catalog, shared));
  expect(inventory(catalog, files(catalog, "ace-music-flash-int4").filter(file => !file.includes("/lm-int4/"))).rows).toHaveLength(1);
});

it("keeps listing leftovers of other models file by file", () => {
  const codec = "yue2/YuE2-Vae-F32.gguf";
  expect(inventory(catalogWithNativeProfiles(), [codec]).rows.map(row => [row.file, row.precision, row.profile])).toEqual([[codec, "F32", undefined]]);
  const audiocraft = catalogWithAudioCraft();
  const encoder = files(audiocraft, "musicgen-small").filter(file => file.includes("/t5-base/"));
  expect(inventory(audiocraft, encoder).rows.map(row => row.file).sort()).toEqual([...encoder].sort());
});

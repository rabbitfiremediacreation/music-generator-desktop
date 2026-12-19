import { nativeProfileFamily } from "./model-browser";
import { modelName, profile, profileModels } from "./model-options";
import type { CatalogModel, CatalogProfile, ModelCatalog, ModelSelection } from "./types";

export interface InstalledModel {
  file: string; role: CatalogModel["role"] | "title" | "vision";
  category?: CatalogModel["category"];
  precision: string; estimated_bytes: number; verified: boolean;
  profile?: CatalogProfile; complete?: boolean;
  /** Every profile that uses these files, such as two engines for the same weights. */
  profiles?: CatalogProfile[];
  /** The files of a row that stands for several. */
  files?: string[];
}

interface FileSet { files: string[]; profiles: CatalogProfile[] }

export type ModelInventorySection = "music" | "text";

/** Profiles with the same files share one installation. The first one in the catalog represents it. */
function fileSets(catalog: ModelCatalog): FileSet[] {
  const sets = new Map<string, FileSet>();
  for (const profile of catalog.profiles ?? []) {
    if (!profile.files.length) continue;
    const key = JSON.stringify(profile.files);
    const set = sets.get(key) ?? { files: profile.files, profiles: [] };
    set.profiles.push(profile);
    sets.set(key, set);
  }
  return [...sets.values()];
}

/** Show local models, including any partial vision installation the user can remove. */
export function installedModels(catalog: ModelCatalog, section: ModelInventorySection) {
  const local = catalog.models.filter(model => model.present || model.verified);
  const sets = fileSets(catalog);
  const owners = (file: string) => sets.filter(set => set.files.includes(file));
  const grouped = new Set<CatalogModel>();
  const groups: InstalledModel[] = [];
  for (const { files, profiles } of sets) {
    const members = profileModels(catalog, profiles[0].selection);
    const present = members.filter(model => model.present || model.verified);
    if (!present.some(model => owners(model.file).length === 1)) continue;
    present.forEach(model => grouped.add(model));
    const primary = members[0];
    const complete = present.length === files.length;
    groups.push({
      file: primary.file, role: primary.role, category: primary.category, profile: profiles[0], profiles, files, complete,
      precision: [...new Set(members.filter(model => model.role === primary.role).map(model => model.precision).filter(Boolean))].join(", "),
      estimated_bytes: present.reduce((total, model) => total + model.estimated_bytes, 0),
      verified: complete && present.every(model => model.verified),
    });
  }
  // Several files that only variants of one model share are listed once, under that model.
  for (const { profiles } of sets) {
    const family = nativeProfileFamily(profiles[0]);
    const left = profileModels(catalog, profiles[0].selection).filter(model => local.includes(model) && !grouped.has(model));
    const variants = new Set(left.flatMap(model => owners(model.file)));
    if (left.length < 2 || [...variants].some(set => nativeProfileFamily(set.profiles[0]) !== family)) continue;
    left.forEach(model => grouped.add(model));
    groups.push({
      file: left[0].file, role: left[0].role, category: left[0].category, precision: "",
      profile: profiles[0], profiles: [...variants].flatMap(set => set.profiles),
      files: left.map(model => model.file), complete: false, verified: false,
      estimated_bytes: left.reduce((total, model) => total + model.estimated_bytes, 0),
    });
  }
  const standalone = local.filter(model => !grouped.has(model)).map((model): InstalledModel =>
    model.role === "language" && !model.category ? { ...model, category: "llm" } : model,
  );
  const rows = [...standalone, ...groups];
  const localSizes = new Map(local.map(model => [model.file, model.estimated_bytes]));
  if ((catalog.title_model.present || catalog.title_model.verified) && !local.some(model => model.file === catalog.title_model.file)) {
    rows.push({ ...catalog.title_model, role: "title", category: "llm", precision: catalog.title_model.file.match(/-(BF16|Q\d_[\w]+)\.gguf$/)?.[1] ?? "—" });
    localSizes.set(catalog.title_model.file, catalog.title_model.estimated_bytes);
  }
  const vision = catalog.vision_model;
  if (vision?.present) {
    const file = vision.files[0].file;
    rows.push({ file, files: vision.files.map(item => item.file), role: "vision", category: "llm", precision: "Q4_K_M + Q8_0",
      estimated_bytes: vision.local_bytes, verified: vision.verified, complete: vision.download_bytes === 0 });
    localSizes.set(file, vision.local_bytes);
  }
  const order = { synthesis: 0, weights: 0, language: 1, dependency: 2, codec: 2, tokenizer: 2, config: 2, license: 2, title: 3, vision: 4 };
  rows.sort((a, b) => order[a.role] - order[b.role] || (a.profile?.name ?? modelName(a.file)).localeCompare(b.profile?.name ?? modelName(b.file)));
  const visible = rows.filter(row => Boolean(row.category) === (section === "text"));
  const files = new Set(visible.flatMap(row => row.files ?? [row.file]));
  const totalBytes = [...files].reduce((total, file) => total + (localSizes.get(file) ?? 0), 0);
  return { rows: visible, totalBytes };
}

/** A complete local model whose checksum proof is missing or outdated. */
export function needsVerification(model: InstalledModel): boolean {
  return model.complete !== false && !model.verified;
}

/** Find where complete models wait for their check. Only models the music picker offers count. */
export function unverifiedSection(catalog: ModelCatalog): ModelInventorySection | undefined {
  const leftover = (model: InstalledModel) => !model.profile &&
    catalog.profiles?.some(({ files }) => files.length > 1 && files.includes(model.file));
  return (["music", "text"] as const).find(section => installedModels(catalog, section).rows.some(model =>
    model.role !== "title" && model.role !== "vision" && needsVerification(model) && !leftover(model)));
}

/** Installed-row activation must use an entirely verified, permitted local profile. */
export function installedSelection(catalog: ModelCatalog, file: string, current: ModelSelection, bundle?: CatalogProfile): ModelSelection | undefined {
  const model = catalog.models.find(item => item.file === file);
  if (!model) return;
  const fixed = bundle ?? catalog.profiles?.find(item => item.selection.provider === model.provider && item.files[0] === file);
  if (!fixed && model.role !== "synthesis") return;
  const recommended = catalog.recommended_profiles.find(item => item.provider === model.provider && item.synthesis === file);
  const language = current.provider === model.provider ? current.language : catalog.model_profiles?.[model.provider]?.language ?? catalog.recommended_profiles.find(item => item.provider === model.provider)?.language ?? "";
  const next = fixed?.selection ?? (catalog.expert_mode ? { provider: model.provider, synthesis: file, language } : recommended);
  if (!next) return;
  const selected = profile(catalog, next);
  if (selected.valid && selected.allowed && selected.verified && selected.compatible) return next;
}

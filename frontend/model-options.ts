import { allowedProfiles, modelAllowed, modelLabel } from "./expert-mode";
import { isOfferedProfile, needsEnginePackage } from "./flash/profile";
import type { CatalogModel, CatalogProfile, ModelCatalog, ModelSelection } from "./types";

export function modelProfile(catalog: ModelCatalog, selection: ModelSelection): CatalogProfile | undefined {
  return catalog.profiles?.find(({ selection: profile }) => profile.provider === selection.provider &&
    profile.synthesis === selection.synthesis && profile.language === selection.language);
}

/** Whether only an engine the app can install is missing for this model. */
export function needsEngine(catalog: ModelCatalog, selection: ModelSelection): boolean {
  if (selection.provider === "ace-step") return catalog.ace_step_available === false && !!catalog.ace_step_package;
  const metadata = modelProfile(catalog, selection);
  return !!metadata && needsEnginePackage(metadata);
}

export function hasModelEngine(catalog: ModelCatalog, selection: ModelSelection): boolean {
  if (selection.provider === "ace-step") return catalog.ace_step_available !== false;
  const metadata = modelProfile(catalog, selection);
  return metadata ? isOfferedProfile(metadata, catalog.hardware.platform) && !needsEnginePackage(metadata) : catalog.ace_step_available === undefined;
}

/** Whether the installed engine of this model is older than the one the app was built with. */
export function hasEngineUpdate(catalog: ModelCatalog, selection: ModelSelection): boolean {
  if (selection.provider === "ace-step") return catalog.ace_step_update_available === true;
  return modelProfile(catalog, selection)?.engine_update_available === true;
}

export function profileModels(catalog: ModelCatalog, selection: ModelSelection): CatalogModel[] {
  const metadata = modelProfile(catalog, selection);
  if (metadata) return metadata.files.flatMap(file => catalog.models.filter(m => m.provider === selection.provider && m.file === file));
  return catalog.models.filter(m => m.provider === selection.provider &&
    (m.role === "dependency" || m.file === selection.synthesis || m.file === selection.language));
}

/** Runtime buffers beside the weights. Mirrors `runtime_bytes` in `src-tauri/src/catalog/memory.rs`. */
function aceStepRuntimeMiB({ role, file }: Pick<CatalogModel, "role" | "file">): number {
  if (role === "language") return file.includes("-4B-") ? 2816 : 2304;
  if (role === "synthesis") return file.includes("-xl-") ? 1536 : 720;
  return 0;
}

/** ACE-Step loads one module at a time, so its largest stage plus 4 GiB for the system decides. */
export function aceStepMemory(models: CatalogModel[], replacement?: Pick<CatalogModel, "role" | "file" | "estimated_bytes">): number {
  const stages = models
    .map(model => model.role === replacement?.role ? replacement : model)
    .map(model => aceStepRuntimeMiB(model) * 1024 ** 2 + model.estimated_bytes);
  return Math.max(0, ...stages) + 4 * 1024 ** 3;
}

export function profile(catalog: ModelCatalog, selection: ModelSelection) {
  const models = profileModels(catalog, selection);
  const metadata = modelProfile(catalog, selection);
  const complete = metadata ? metadata.files.length > 0 && models.length === metadata.files.length :
    catalog.providers.some(p => p.id === selection.provider && p.status === "available") &&
    models.some(m => m.role === "synthesis" && m.file === selection.synthesis) &&
    models.some(m => m.role === "language" && m.file === selection.language);
  const valid = complete && hasModelEngine(catalog, selection) && (metadata?.available ?? true);
  const installable = complete && needsEngine(catalog, selection);
  const filesVerified = complete && models.every(m => m.verified);
  const platforms = [...(metadata?.platforms ?? []), ...(metadata?.evaluation_platforms ?? [])]
    .filter(platform => platform.os === catalog.hardware.platform);
  const memory = metadata?.estimated_ram_bytes ?? aceStepMemory(models);
  const minimumRam = metadata ? (platforms.length ? Math.min(...platforms.map(platform => platform.minimum_ram_bytes)) : 0) : memory;
  const synthesis = models.find(m => m.role === "synthesis");
  return {
    models, metadata, complete, valid, filesVerified, allowed: modelAllowed(selection, catalog.expert_mode, allowedProfiles(catalog)), memory, compatible: (valid || installable) && minimumRam <= catalog.hardware.ram_bytes,
    verified: valid && filesVerified,
    download: models.filter(m => !m.present).reduce((n, m) => n + Math.max(0, m.estimated_bytes - m.partial_bytes), 0),
    steps: synthesis?.suggested_steps ?? synthesis?.recommended_steps,
  };
}

export function modelName(file: string): string {
  return modelLabel(file, true);
}

export function modelRoleLabel(role: CatalogModel["role"] | "title" | "vision"): string {
  return {
    synthesis: "dit", language: "desktop_language_model", dependency: "picker_dependencies", title: "title_model",
    weights: "provider_weights", codec: "provider_codec", tokenizer: "provider_tokenizer",
    config: "provider_config", license: "provider_license_file", vision: "vision_model",
  }[role];
}

/** List what Simple Mode recommends, plus the current starter while it is still allowed. */
export function modelOptions(catalog: ModelCatalog, selection: ModelSelection, role: "synthesis" | "language", compatibleOnly: boolean): CatalogModel[] {
  const field = role === "synthesis" ? "synthesis" : "language";
  return catalog.models.filter(m => {
    if (m.provider !== selection.provider || m.role !== role) return false;
    if (!catalog.expert_mode) {
      if (m.file === selection[field] && profile(catalog, selection).allowed) return true;
      return catalog.recommended_profiles.some(p => p.provider === selection.provider &&
        (role === "synthesis" ? p.synthesis === m.file : p.synthesis === selection.synthesis && p.language === m.file));
    }
    return !compatibleOnly || m.file === selection[field] || profile(catalog, { ...selection, [field]: m.file }).compatible;
  });
}

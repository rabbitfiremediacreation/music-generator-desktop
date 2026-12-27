import type { CatalogProfile, ModelAbilities, ModelCatalog, Song } from "../types";

export const FLASH_PROVIDER = "ace-music-flash";

const isFlash = ({ capabilities }: { capabilities: ModelAbilities }) => capabilities.flash_options === true;

/** The publisher's Python service, which the app installs on request. The native engine is part of the app's engines. */
const usesService = ({ capabilities }: CatalogProfile) => capabilities.flash_service === true;

/** The app withholds the publisher's service on this system for now (#502); nothing can be set up. */
export const isWithheldFlash = (profile: CatalogProfile | undefined) => profile?.unavailable_reason === "flash_windows_on_hold";

/** Whether setting up this profile includes the publisher's runtime. */
export const needsFlashRuntime = (profile: CatalogProfile) => usesService(profile) && profile.engine_installed === false;

/** Only the license decision or the runtime is missing; the dialog in the model picker provides both. */
export function needsFlashSetup(profile: CatalogProfile | undefined): profile is CatalogProfile {
  if (!profile || !isFlash(profile) || profile.available) return false;
  return profile.unavailable_reason === "flash_consent_required" || (usesService(profile) && profile.unavailable_reason === "engine_install_required");
}

/** Only an engine the app can install keeps this profile from running here. The publisher's service has its own setup. */
export const needsEnginePackage = (profile: CatalogProfile) => !usesService(profile) && profile.engine_installed === false && !!profile.engine_package &&
  (profile.unavailable_reason === "engine_install_required" || profile.unavailable_reason === "flash_consent_required");

/** Profiles are listed before their engine is installed if the picker can install it. */
export function isOfferedProfile(profile: CatalogProfile, os: string): boolean {
  if (usesService(profile)) return profile.platforms.some(platform => platform.os === os);
  return profile.engine_installed !== false || needsEnginePackage(profile);
}

/** Variants of the publisher's service. */
export function flashVariants(catalog: Pick<ModelCatalog, "profiles" | "hardware" | "models">) {
  return (catalog.profiles ?? []).filter(profile => usesService(profile) && isOfferedProfile(profile, catalog.hardware.platform))
    .map(profile => {
      const files = catalog.models.filter(model => model.provider === FLASH_PROVIDER && profile.files.includes(model.file));
      return {
        profile, precision: files.find(model => model.precision)?.precision ?? "",
        bytes: files.reduce((total, model) => total + model.estimated_bytes, 0),
        installed: files.length > 0 && files.every(model => model.verified),
      };
    });
}

/** The catalog lists the smallest variant first, which the publisher also uses by default. */
export function recommendedFlashVariant(catalog: ModelCatalog): string | undefined {
  return flashVariants(catalog).find(({ profile }) => profile.available || needsFlashSetup(profile))?.precision;
}

export function isFlashSong(song: Pick<Song, "engine" | "params">): boolean {
  return (song.params.model_selection?.provider ?? song.engine) === FLASH_PROVIDER;
}

interface FlashResult {
  session_id?: string; score?: string | null; draft?: boolean; plan?: { duration?: number } | null;
  /** Only from engines that offer these settings. */
  dit_precision?: string | null; low_vram?: boolean | null;
}

export function flashResult(song: Pick<Song, "result_meta">): FlashResult | undefined {
  const value = song.result_meta?.flash;
  return value && typeof value === "object" ? value : undefined;
}

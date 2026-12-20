import type { CatalogProfile } from "./types";

type Translate = (key: string, ...args: (string | number)[]) => string;

/** Localized reason why the generation policy refuses new songs. Only Flash reasons have a text of their own. */
export function policyUnavailableText(reason: string | null | undefined, t: Translate): string {
  return t(reason?.startsWith("flash_") ? reason : "provider_unavailable");
}

/** Localized reason why a profile cannot run here; names the required and available memory when RAM or VRAM is missing. */
export function profileUnavailableText(profile: Pick<CatalogProfile, "unavailable_reason" | "unavailable_ram" | "unavailable_vram">, t: Translate, bytes: (value: number) => string): string {
  const { unavailable_ram: ram, unavailable_vram: vram } = profile;
  if (ram) return t("provider_ram_required", bytes(ram.required_bytes), bytes(ram.available_bytes));
  if (vram) return vram.available_bytes === null
    ? t("provider_vram_unknown", bytes(vram.required_bytes))
    : t("provider_vram_required", bytes(vram.required_bytes), bytes(vram.available_bytes));
  return t(profile.unavailable_reason || "provider_unavailable");
}

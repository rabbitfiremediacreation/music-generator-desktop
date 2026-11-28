import type { CatalogProfile } from "./types";

type Translate = (key: string, ...args: (string | number)[]) => string;

/** Localized reason why a profile cannot run here; names both RAM values when only RAM is missing. */
export function profileUnavailableText(profile: Pick<CatalogProfile, "unavailable_reason" | "unavailable_ram">, t: Translate, bytes: (value: number) => string): string {
  const ram = profile.unavailable_ram;
  if (ram) return t("provider_ram_required", bytes(ram.required_bytes), bytes(ram.available_bytes));
  return t(profile.unavailable_reason || "provider_unavailable");
}

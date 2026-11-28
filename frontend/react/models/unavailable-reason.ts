import type { CatalogProfile } from "../../types";

type Translate = (key: string, ...args: (string | number)[]) => string;

/** Translate why a profile is locked; a memory shortfall names the required and the installed RAM. */
export function unavailableReason(profile: CatalogProfile, ramBytes: number, t: Translate, bytes: (value: number) => string): string {
  const reason = profile.unavailable_reason || "provider_unavailable";
  return profile.required_ram_bytes ? t(reason, bytes(profile.required_ram_bytes), bytes(ramBytes)) : t(reason);
}

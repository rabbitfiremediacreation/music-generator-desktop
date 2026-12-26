import { hasModelEngine, profile } from "../model-options";
import { needsFlashSetup } from "../flash/profile";
import type { CatalogProfile, ModelCatalog, ModelSelection } from "../types";

/** What stands between the user and a model: its files or license, its engine, or this computer. */
export type Readiness =
  | { state: "ready"; selection: ModelSelection }
  | { state: "setup"; selection: ModelSelection }
  | { state: "engine" }
  | { state: "unavailable"; profile?: CatalogProfile };

/** Find the next step towards a model of `provider` that no option offers yet. */
export function missingStep(catalog: ModelCatalog, provider: string): Exclude<Readiness, { state: "ready" }> {
  const here = (catalog.profiles ?? []).filter(item => item.selection.provider === provider &&
    item.platforms.some(platform => platform.os === catalog.hardware.platform));
  const usable = here.find(item =>
    (hasModelEngine(catalog, item.selection) && profile(catalog, item.selection).compatible) || needsFlashSetup(item));
  if (usable) return { state: "setup", selection: usable.selection };
  if (here.some(item => item.unavailable_reason === "engine_install_required")) return { state: "engine" };
  return { state: "unavailable", profile: here[0] };
}

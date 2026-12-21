import type { CityPalette, CityScene } from "./city";
import type { FeatureId } from "./tour";

interface District { scene: CityScene; palette: CityPalette }

/** The city behind the page moves to this look while the section is on screen. */
export const districts: Record<FeatureId | "hero" | "download", District> = {
  hero: { scene: "skyline", palette: "prism" },
  create: { scene: "market", palette: "ember" },
  mix: { scene: "soundwall", palette: "volt" },
  master: { scene: "loft", palette: "arctic" },
  remix: { scene: "grid", palette: "prism" },
  themes: { scene: "skyline", palette: "arctic" },
  mcp: { scene: "loft", palette: "prism" },
  engines: { scene: "market", palette: "volt" },
  offline: { scene: "drive", palette: "ember" },
  download: { scene: "sea", palette: "prism" },
};

/** Attributes that make an element a district of the city. */
export const districtOf = (id: keyof typeof districts) => ({ "data-district": id, "data-scene": districts[id].scene, "data-palette": districts[id].palette });

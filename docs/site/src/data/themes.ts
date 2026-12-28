import type { ImageMetadata } from "astro";
import morning from "../../../../assets/observer/site/studio-morning.webp";
import rain from "../../../../assets/observer/site/studio-rain.webp";
import cybertekDe from "../assets/city/studio-de.webp";
import cybertekEn from "../assets/city/studio-en.webp";
import bunker from "../assets/themes/techno-bunker.webp";
import classic from "../assets/themes/classic.webp";
import forest from "../assets/themes/fairy-forest.webp";
import lofi from "../assets/themes/lofi.webp";
import triphop from "../assets/themes/triphop.webp";
import type { Locale, LocalizedText } from "./releases";

interface StudioTheme {
  id: string;
  name: LocalizedText;
  images: Record<Locale, ImageMetadata>;
  /** Colors of the app theme. The section around the picture uses them too, and CyberTek leaves the city visible. */
  colors: { background: string; text: string; accent: string };
}

/** Most pictures exist with the German interface only. */
const germanOnly = (image: ImageMetadata) => ({ de: image, en: image });
const sameName = (name: string): LocalizedText => ({ de: name, en: name });

export const studioThemes: readonly StudioTheme[] = [
  { id: "morning", name: { de: "Observer · Morgen", en: "Observer · Morning" }, images: germanOnly(morning), colors: { background: "#fff3da", text: "#291609", accent: "#611e0d" } },
  { id: "rain", name: { de: "Observer · Regen", en: "Observer · Rain" }, images: germanOnly(rain), colors: { background: "#071516", text: "#fffaf0", accent: "#efc38a" } },
  { id: "cybertek", name: sameName("CyberTek"), images: { de: cybertekDe, en: cybertekEn }, colors: { background: "transparent", text: "#eef0f4", accent: "var(--c)" } },
  { id: "fairy-forest", name: { de: "Feenwald", en: "Fairy Forest" }, images: germanOnly(forest), colors: { background: "#091c1d", text: "#f5f3da", accent: "#a4e7c5" } },
  { id: "triphop", name: sameName("Triphop"), images: germanOnly(triphop), colors: { background: "#181322", text: "#f4edf7", accent: "#c8a8ee" } },
  { id: "lofi", name: sameName("Lofi"), images: germanOnly(lofi), colors: { background: "#f2e7d9", text: "#382c28", accent: "#3e6555" } },
  { id: "techno-bunker", name: sameName("Techno Bunker"), images: germanOnly(bunker), colors: { background: "#0b1010", text: "#edf2e8", accent: "#d7fb54" } },
  { id: "classic", name: sameName("Classic"), images: germanOnly(classic), colors: { background: "#0c0e12", text: "#eef0f4", accent: "#d1a75c" } },
];

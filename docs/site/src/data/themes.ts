import type { ImageMetadata } from "astro";
import bunker from "../assets/themes/techno-bunker.webp";
import classic from "../assets/themes/classic.webp";
import forest from "../assets/themes/fairy-forest.webp";
import lofi from "../assets/themes/lofi.webp";
import triphop from "../assets/themes/triphop.webp";
import type { LocalizedText } from "./releases";

interface StudioTheme {
  id: string;
  name: LocalizedText;
  image: ImageMetadata;
  /** Colors of the app theme; the section around the picture uses them too. */
  colors: { background: string; text: string; accent: string };
}

const sameName = (name: string): LocalizedText => ({ de: name, en: name });

export const studioThemes: readonly StudioTheme[] = [
  { id: "fairy-forest", name: { de: "Feenwald", en: "Fairy Forest" }, image: forest, colors: { background: "#091c1d", text: "#f5f3da", accent: "#a4e7c5" } },
  { id: "triphop", name: sameName("Triphop"), image: triphop, colors: { background: "#181322", text: "#f4edf7", accent: "#c8a8ee" } },
  { id: "lofi", name: sameName("Lofi"), image: lofi, colors: { background: "#f2e7d9", text: "#382c28", accent: "#3e6555" } },
  { id: "techno-bunker", name: sameName("Techno Bunker"), image: bunker, colors: { background: "#0b1010", text: "#edf2e8", accent: "#d7fb54" } },
  { id: "classic", name: sameName("Classic"), image: classic, colors: { background: "#0c0e12", text: "#eef0f4", accent: "#d1a75c" } },
];

import type { LocalizedText } from "./releases";

/** What v0.4.0 does on its own, and what needs a connection. */
export const networkTasks: readonly { name: LocalizedText; online: boolean }[] = [
  { name: { de: "Songs erzeugen", en: "Create songs" }, online: false },
  { name: { de: "Spuren trennen", en: "Separate stems" }, online: false },
  { name: { de: "Mischen", en: "Mix" }, online: false },
  { name: { de: "Anhören", en: "Listen" }, online: false },
  { name: { de: "Exportieren", en: "Export" }, online: false },
  { name: { de: "Modelle laden", en: "Download models" }, online: true },
  { name: { de: "Nach Updates suchen", en: "Check for updates" }, online: true },
];

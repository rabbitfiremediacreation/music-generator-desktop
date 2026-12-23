import { acemusicCppText } from "./acemusic-cpp-messages";
import type { LabsEngine } from "./api";
import { flashVulkanText } from "./flash-vulkan-messages";

/** What each engine says about itself. */
export interface LabsEngineText {
  title: string;
  notice: string;
  origin: string;
  engine_missing: string;
  model_missing: (size: string) => string;
  plan_hint: string;
  queued: string;
}

const en = {
  badge: "HIGHLY EXPERIMENTAL",
  license_needed: "The model needs your agreement to its license first.",
  license_review: "Review license",
  model_unchecked: "The model files are here but not checked yet.",
  space_low: "There is not enough free storage for the model.",
  download: "Download model",
  check: "Check model files",
  cancel: "Cancel",
  description: "Description",
  description_placeholder: "Warm jazz trio with piano, upright bass and brushed drums",
  vocals: "With vocals",
  lyrics: "Lyrics",
  duration: (min: number, max: number) => `Length in seconds (${min} to ${max})`,
  seed: "Seed (empty: random)",
  generate: "Generate song",
  report: "Test report of the last run",
  report_hint: "The report contains technical data only, no lyrics, descriptions or folders. The app sends nothing. You decide whether to share it.",
  report_copy: "Copy test report",
  report_copied: "Test report copied",
  report_copy_failed: "Copying failed. Select the text and copy it yourself.",
};

const de: typeof en = {
  badge: "HIGHLY EXPERIMENTAL",
  license_needed: "Das Modell braucht zuerst deine Zustimmung zur Lizenz.",
  license_review: "Lizenz prüfen",
  model_unchecked: "Die Modelldateien sind vorhanden, aber noch nicht geprüft.",
  space_low: "Der freie Speicherplatz reicht für das Modell nicht aus.",
  download: "Modell herunterladen",
  check: "Modelldateien prüfen",
  cancel: "Abbrechen",
  description: "Beschreibung",
  description_placeholder: "Warmes Jazztrio mit Klavier, Kontrabass und Besenschlagzeug",
  vocals: "Mit Gesang",
  lyrics: "Songtext",
  duration: (min, max) => `Länge in Sekunden (${min} bis ${max})`,
  seed: "Seed (leer: zufällig)",
  generate: "Song erzeugen",
  report: "Testbericht des letzten Laufs",
  report_hint: "Der Bericht enthält nur technische Daten, keine Songtexte, Beschreibungen oder Ordner. Die App sendet nichts. Du entscheidest, ob du ihn weitergibst.",
  report_copy: "Testbericht kopieren",
  report_copied: "Testbericht kopiert",
  report_copy_failed: "Kopieren hat nicht geklappt. Markiere den Text und kopiere ihn selbst.",
};

const engines = { labs_flash_vulkan: flashVulkanText, labs_acemusic_cpp: acemusicCppText };

/** Texts of a Labs window in German or English. */
export function labsText(engine: LabsEngine, language: string) {
  return language === "de" ? { ...de, ...engines[engine].de } : { ...en, ...engines[engine].en };
}

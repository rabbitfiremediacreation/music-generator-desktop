import type { LocalizedText } from "./releases";

interface EngineRow { name: string; creates: LocalizedText; runsOn: LocalizedText }

const everySystem: LocalizedText = { de: "macOS, Windows, Linux", en: "macOS, Windows, Linux" };
const everySystemFrom = (macMemory: number, graphicsMemory: number): LocalizedText => ({
  de: `Apple Silicon ab ${macMemory} GiB, Windows und Linux ab ${graphicsMemory} GB VRAM`,
  en: `Apple Silicon, ${macMemory} GiB and up; Windows and Linux, ${graphicsMemory} GB VRAM and up`,
});

/** Models with their smallest supported configuration, as listed in the README of the app. */
export const engineRows: readonly EngineRow[] = [
  { name: "ACE-Step 1.5", creates: { de: "Gesang, Instrumental, Remix", en: "Vocals, instrumentals, remixes" }, runsOn: everySystem },
  { name: "ACE Music v1 Flash", creates: { de: "Gesang, Instrumental, Umbau über die Partitur", en: "Vocals, instrumentals, rework through the score" }, runsOn: { de: "Apple Silicon ab 24 GiB, Windows und Linux mit NVIDIA ab 7,5 GiB VRAM", en: "Apple Silicon, 24 GiB and up; Windows and Linux with NVIDIA, 7.5 GiB VRAM and up" } },
  { name: "YuE2", creates: { de: "Songs mit Gesang", en: "Songs with vocals" }, runsOn: everySystemFrom(16, 8) },
  { name: "HeartMuLa", creates: { de: "Songs mit Gesang", en: "Songs with vocals" }, runsOn: everySystemFrom(24, 12) },
  { name: "Stable Audio 3", creates: { de: "Instrumental, Soundeffekte", en: "Instrumentals, sound effects" }, runsOn: everySystemFrom(16, 6) },
  { name: "MuLaCover", creates: { de: "Remix aus einer Aufnahme", en: "Remixes from a recording" }, runsOn: everySystemFrom(24, 12) },
  { name: "Mimetic A0", creates: { de: "Kurze Clips", en: "Short clips" }, runsOn: { de: "Apple Silicon ab 16 GiB", en: "Apple Silicon, 16 GiB and up" } },
  { name: "Text2midi", creates: { de: "MIDI-Dateien", en: "MIDI files" }, runsOn: { de: "Apple Silicon, Windows, Linux ab 8 GB RAM", en: "Apple Silicon, Windows, Linux, 8 GB RAM and up" } },
];

import type { LocalizedText } from "./releases";

interface EngineRow { name: string; creates: LocalizedText; runsOn: LocalizedText }

const appleSilicon = (gigabytes: number): LocalizedText => ({ de: `Apple Silicon ab ${gigabytes} GiB`, en: `Apple Silicon, ${gigabytes} GiB and up` });

/** Models of v0.3.0 with their platforms, as listed in the tagged README. */
export const engineRows: readonly EngineRow[] = [
  { name: "ACE-Step 1.5", creates: { de: "Gesang, Instrumental, Remix", en: "Vocals, instrumentals, remixes" }, runsOn: { de: "macOS, Windows, Linux", en: "macOS, Windows, Linux" } },
  { name: "YuE2", creates: { de: "Songs mit Gesang", en: "Songs with vocals" }, runsOn: appleSilicon(16) },
  { name: "HeartMuLa", creates: { de: "Songs mit Gesang", en: "Songs with vocals" }, runsOn: appleSilicon(64) },
  { name: "Stable Audio 3", creates: { de: "Instrumental, Soundeffekte", en: "Instrumentals, sound effects" }, runsOn: appleSilicon(64) },
  { name: "MuLaCover", creates: { de: "Remix aus einer Aufnahme", en: "Remixes from a recording" }, runsOn: appleSilicon(64) },
  { name: "Mimetic A0", creates: { de: "Kurze Clips", en: "Short clips" }, runsOn: appleSilicon(16) },
  { name: "Text2midi", creates: { de: "MIDI-Dateien", en: "MIDI files" }, runsOn: appleSilicon(8) },
];

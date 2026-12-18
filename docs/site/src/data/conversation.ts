import type { LocalizedText } from "./releases";

/** An example request and the MCP tools of v0.4.0 that answer it. */
export const request: LocalizedText = {
  de: "Erzeuge drei ruhige Klavierstücke mit je 60 Sekunden und exportiere sie als MP3.",
  en: "Create three calm piano pieces of 60 seconds each and export them as MP3.",
};

export const toolCalls: readonly { tool: string; detail: string; meaning: LocalizedText }[] = [
  { tool: "generate_music", detail: "variants: 3, duration: 60", meaning: { de: "Drei Aufträge landen in der Queue.", en: "Three jobs join the queue." } },
  { tool: "get_song", detail: "wait_seconds: 30", meaning: { de: "Der Assistent wartet, bis sie fertig sind.", en: "The assistant waits until they are done." } },
  { tool: "export_file", detail: "format: mp3_320", meaning: { de: "Die Dateien liegen in deinem Ordner.", en: "The files are in your folder." } },
];

const en = {
  settings: "Magenta sampling",
  temperature: "Temperature",
  top_k: "Top-k",
  cfg_musiccoca: "Style guidance (CFG)",
  drumless: "Without drums",
  reset: "Reset Magenta settings",
  help: "These values reach the native Magenta recorder. Leave a field blank to keep the pinned MLX default. Live style mixes and MIDI stay disabled.",
  magenta_invalid_options: "Check the Magenta sampling values. Temperature must be between 0 and 5, top-k between 1 and 1024, and style CFG between 0 and 20.",
};

const de: typeof en = {
  settings: "Magenta-Sampling",
  temperature: "Temperatur",
  top_k: "Top-k",
  cfg_musiccoca: "Stil-Guidance (CFG)",
  drumless: "Ohne Schlagzeug",
  reset: "Magenta-Einstellungen zurücksetzen",
  help: "Diese Werte erreichen den nativen Magenta-Rekorder. Ein leeres Feld behält den gepinnten MLX-Standard. Live-Stilwechsel und MIDI bleiben deaktiviert.",
  magenta_invalid_options: "Prüfe die Magenta-Samplingwerte. Temperatur muss zwischen 0 und 5 liegen, Top-k zwischen 1 und 1024, Stil-CFG zwischen 0 und 20.",
};

export const magentaText = (language: string) => language === "de" ? de : en;

export function magentaErrorText(message: string, language: string): string {
  const t = magentaText(language);
  return message.startsWith("magenta_") && Object.hasOwn(t, message) ? t[message as keyof typeof t] : message;
}

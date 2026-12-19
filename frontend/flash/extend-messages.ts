const en = {
  extend: "Extend",
  hint: (position: string) => `The new version keeps the recording up to about ${position} and continues from there.`,
  length: "New length in seconds",
  range: (shortest: number, longest: number) => `${shortest} to ${longest} s`,
  lyrics: "Lyrics of the whole song",
  lyrics_hint: "Add new lyrics at the end. The part already sung stays the same.",
  start: "Extend song",
  queued: "The extended version is in the queue.",
  extended: (position: string) => `Extended from ${position}`,
  again: "Try again with a new seed",
};

const de: typeof en = {
  extend: "Verlängern",
  hint: position => `Die neue Version behält die Aufnahme bis etwa ${position}. Ab dort entsteht die Fortsetzung.`,
  length: "Neue Länge in Sekunden",
  range: (shortest, longest) => `${shortest} bis ${longest} s`,
  lyrics: "Text des ganzen Songs",
  lyrics_hint: "Ergänze bei Bedarf am Ende Text. Was schon gesungen wurde, bleibt.",
  start: "Song verlängern",
  queued: "Die verlängerte Version ist in der Warteschlange.",
  extended: position => `Verlängert ab ${position}`,
  again: "Neuer Versuch mit neuem Seed",
};

export const extendText = (language: string) => language === "de" ? de : en;

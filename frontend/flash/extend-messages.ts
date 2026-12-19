const en = {
  extend: "Extend song",
  hint: (position: string) => `The song goes on as another version, and the original is kept. The last seconds from about ${position} are generated anew. Results vary, so a second try can be worthwhile.`,
  length: "New length in seconds",
  range: (shortest: number, longest: number) => `${shortest} to ${longest} s`,
  lyrics: "Lyrics of the whole song",
  lyrics_hint: "Optional: add more lyrics at the end. What was already sung stays.",
  start: "Extend",
  queued: "The extended version is in the queue.",
  extended: (position: string) => `Extended from ${position}`,
  again: "Try again with a new seed",
};

const de: typeof en = {
  extend: "Song verlängern",
  hint: position => `Der Song geht als weitere Version weiter, das Original bleibt erhalten. Die letzten Sekunden ab etwa ${position} entstehen neu. Das Ergebnis schwankt, ein zweiter Versuch kann sich lohnen.`,
  length: "Neue Länge in Sekunden",
  range: (shortest, longest) => `${shortest} bis ${longest} s`,
  lyrics: "Text des ganzen Songs",
  lyrics_hint: "Optional: Ergänze am Ende weiteren Text. Was schon gesungen wurde, bleibt.",
  start: "Verlängern",
  queued: "Die verlängerte Version ist in der Warteschlange.",
  extended: position => `Verlängert ab ${position}`,
  again: "Neuer Versuch mit neuem Seed",
};

export const extendText = (language: string) => language === "de" ? de : en;

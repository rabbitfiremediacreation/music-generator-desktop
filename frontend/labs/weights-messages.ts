const en = {
  heading: "Weights",
  kind: "Origin",
  adapted: "Adapted weights",
  adapted_hint: "Converted by a third party. ACE Music neither published nor checked these files.",
  converted_by: "Converted by",
  format: "Format",
  original: "Original",
  license: "License",
  contained: "Also contained",
  language_detection: "py3langid language detection (BSD)",
  options: "Weights and graphics memory",
  options_hint: "Q8_0 is the smaller download. Low VRAM keeps only one model at a time on the graphics card, which needs less memory and takes longer.",
};

const de: typeof en = {
  heading: "Gewichte",
  kind: "Herkunft",
  adapted: "Angepasste Gewichte",
  adapted_hint: "Von Dritten umgewandelt. ACE Music hat diese Dateien weder veröffentlicht noch geprüft.",
  converted_by: "Umgewandelt von",
  format: "Format",
  original: "Original",
  license: "Lizenz",
  contained: "Außerdem enthalten",
  language_detection: "Spracherkennung py3langid (BSD)",
  options: "Gewichte und Grafikspeicher",
  options_hint: "Q8_0 ist der kleinere Download. Low VRAM hält immer nur ein Modell auf der Grafikkarte. Das braucht weniger Speicher und dauert länger.",
};

export const weightsText = (language: string) => language === "de" ? de : en;

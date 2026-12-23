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
  quantization_hint: "Applies to language model and DiT together. BF16 keeps the number format of the official weights. Q8_0, Q6_K and Q5_K_M round them to about 8, 6 and 5 bits per value.",
  language_model: "Language model",
  language_model_hint: "This choice changes only the language model. lm stores it in BF16, lm-int8 in 8-bit and lm-int4 in 4-bit integers. The smaller ones save download and storage, but do not lower the peak demand for graphics memory, because the DiT alone needs more than the language model.",
  size_hint: "The sizes are complete downloads. Files that several versions share are loaded only once.",
  low_vram_hint: "Low VRAM keeps only one model at a time on the graphics card, which needs less memory and takes longer.",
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
  quantization_hint: "Gilt gemeinsam für Sprachmodell und DiT. BF16 behält das Zahlenformat der offiziellen Gewichte. Q8_0, Q6_K und Q5_K_M runden sie auf etwa 8, 6 und 5 Bit je Wert.",
  language_model: "Sprachmodell",
  language_model_hint: "Die Auswahl ändert nur das Sprachmodell. lm speichert es in BF16, lm-int8 in 8-Bit- und lm-int4 in 4-Bit-Ganzzahlen. Die kleineren sparen Download und Speicherplatz, senken aber nicht den Spitzenbedarf an Grafikspeicher, weil der DiT allein mehr belegt als das Sprachmodell.",
  size_hint: "Die Größen gelten für den vollständigen Download. Dateien, die mehrere Varianten gemeinsam haben, werden nur einmal geladen.",
  low_vram_hint: "Low VRAM hält immer nur ein Modell auf der Grafikkarte. Das braucht weniger Speicher und dauert länger.",
};

export const weightsText = (language: string) => language === "de" ? de : en;

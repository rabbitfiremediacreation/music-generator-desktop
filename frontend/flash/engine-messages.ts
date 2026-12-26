const en = {
  dit_hint: "Precision of the diffusion transformer (DiT), which turns the written music into sound. 8-bit and 4-bit need less memory. Even with the same seed, a different song can result.",
  dit_scope: "Applies to new songs. Retakes, extended songs and other quality levels keep the precision of the original.",
  low_vram_hint: "Keeps only the parts of the model in memory that are computing. Every song loads the models again and therefore takes longer, also after a pause. Preview, pause and resume still work. A change applies from the next song.",
  low_vram_required: "Always on for this computer, because all parts of the model together do not fit into its memory. Every song loads the models again and therefore takes longer.",
  other_parts: "The language model, drafter and text encoders use 4-bit or 8-bit, as chosen with the model.",
};

const de: typeof en = {
  dit_hint: "Genauigkeit des Diffusion Transformers (DiT), der aus der geschriebenen Musik den Klang macht. 8-bit und 4-bit brauchen weniger Speicher. Auch bei gleichem Seed kann ein anderer Song entstehen.",
  dit_scope: "Gilt für neue Songs. Retake, Verlängern und andere Qualitätsstufen behalten die Precision des Originals.",
  low_vram_hint: "Hält nur die Modellteile im Speicher, die gerade rechnen. Jeder Song lädt die Modelle neu und dauert dadurch länger, auch nach einer Pause. Vorschau, Pause und Fortsetzen bleiben. Eine Änderung gilt ab dem nächsten Song.",
  low_vram_required: "Auf diesem Computer immer an, weil nicht alle Modellteile zugleich in den Arbeitsspeicher passen. Jeder Song lädt die Modelle neu und dauert dadurch länger.",
  other_parts: "Sprachmodell, Drafter und Text-Encoder rechnen mit 4-bit oder 8-bit, je nach Modellauswahl.",
};

export const engineText = (language: string) => language === "de" ? de : en;

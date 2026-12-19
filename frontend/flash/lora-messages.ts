const en = {
  hint: "Use an own LoRA for the language model of ACE Music v1 Flash, as a .safetensors file or as a PEFT folder. The app copies it into the model folder. It neither offers nor downloads LoRAs for Flash.",
  rights: "Only use LoRAs you have the rights to. The license forbids imitating real singers without their consent (Exhibit A).",
  choose_file: "Choose file",
  choose_folder: "Choose folder",
  installed: "Own LoRAs",
  damaged: "This copy is damaged. Add the LoRA again.",
  checksum: "Checksum",
  strength: (scale: string) => `Strength ${scale}`,
};

const de: typeof en = {
  hint: "Nutze eine eigene LoRA für das Sprachmodell von ACE Music v1 Flash, als .safetensors-Datei oder als PEFT-Ordner. Die App kopiert sie in den Modellordner. Sie bietet für Flash keine LoRAs an und lädt auch keine herunter.",
  rights: "Verwende nur LoRAs, an denen du die Rechte hast. Die Lizenz verbietet es, echte Sängerinnen und Sänger ohne deren Zustimmung nachzuahmen (Exhibit A).",
  choose_file: "Datei wählen",
  choose_folder: "Ordner wählen",
  installed: "Eigene LoRAs",
  damaged: "Diese Kopie ist beschädigt. Füge die LoRA erneut hinzu.",
  checksum: "Prüfsumme",
  strength: scale => `Stärke ${scale}`,
};

export const loraText = (language: string) => language === "de" ? de : en;

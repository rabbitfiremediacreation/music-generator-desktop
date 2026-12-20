const en = {
  manage: "Manage",
  title: "Manage Flash LoRAs",
  hint: "Choose your own .safetensors file or PEFT folder for the ACE Music v1 Flash language model. The app copies it to the models folder. It does not search for, suggest or download Flash LoRAs.",
  rights: "Only use LoRAs you have the rights to. The license forbids imitating real singers without their consent (Exhibit A).",
  choose_file: "Choose file",
  choose_folder: "Choose folder",
  installed: "Your LoRAs",
  empty: "You haven’t added a Flash LoRA yet.",
  remove: (name: string) => `Delete the app’s copy of “${name}”? Your original file will be kept.`,
  damaged: "This copy is damaged. Add the LoRA again.",
  checksum: "Checksum",
  strength: (scale: string) => `Strength ${scale}`,
};

const de: typeof en = {
  manage: "Verwalten",
  title: "Flash-LoRAs verwalten",
  hint: "Wähle eine eigene .safetensors-Datei oder einen PEFT-Ordner für das Sprachmodell von ACE Music v1 Flash. Die App kopiert die LoRA in den Modellordner. Für Flash sucht die App keine LoRAs, bietet keine an und lädt keine herunter.",
  rights: "Verwende nur LoRAs, an denen du die Rechte hast. Die Lizenz verbietet es, echte Sängerinnen und Sänger ohne deren Zustimmung nachzuahmen (Exhibit A).",
  choose_file: "Datei wählen",
  choose_folder: "Ordner wählen",
  installed: "Eigene LoRAs",
  empty: "Du hast noch keine Flash-LoRA hinzugefügt.",
  remove: name => `Die Kopie von „${name}“ aus der App löschen? Die Originaldatei bleibt erhalten.`,
  damaged: "Diese Kopie ist beschädigt. Füge die LoRA erneut hinzu.",
  checksum: "Prüfsumme",
  strength: scale => `Stärke ${scale}`,
};

export const loraText = (language: string) => language === "de" ? de : en;

import { I18N } from "./i18n.js";

Object.assign(I18N.en, {
  download_format: "Download format",
  download_zip_format: "Audio format in ZIP",
  download_original: "Without conversion",
  download_default: "Default download format",
  download_default_hint: "This format appears first when downloading.",
  audio_conversion_failed: "Couldn't convert the audio. Try downloading it without conversion.",
  audio_export_format_unavailable: "No encoder is available for this format.",
  audio_export_extension_mismatch: "Use a file extension that matches the selected audio format.",
});
Object.assign(I18N.de, {
  download_format: "Downloadformat",
  download_zip_format: "Audioformat im ZIP",
  download_original: "Ohne Umwandlung",
  download_default: "Standardformat für Downloads",
  download_default_hint: "Dieses Format steht beim Download an erster Stelle.",
  audio_conversion_failed: "Die Audiodatei konnte nicht umgewandelt werden. Versuche, sie ohne Umwandlung herunterzuladen.",
  audio_export_format_unavailable: "Für dieses Format ist kein Encoder verfügbar.",
  audio_export_extension_mismatch: "Verwende die Dateiendung des gewählten Audioformats.",
});

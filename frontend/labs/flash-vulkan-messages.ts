import { I18N } from "../i18n.js";
import type { LabsEngineText } from "./messages";

const errorsEn = {
  flash_vulkan_unavailable: "This Labs feature exists only in Develop builds for Windows and in development builds you compile yourself.",
  flash_vulkan_disabled: "Turn on “ACE Music v1 Flash with Vulkan” in Settings under Labs first.",
  flash_vulkan_labs_only: "This Labs model works only in its Labs window. It cannot become the default model.",
  flash_vulkan_unsupported_option: "The Vulkan engine does not support one of the chosen options. Nothing was generated.",
  flash_vulkan_invalid_options: "Check tempo (whole numbers from 1 to 300), key and meter.",
  flash_vulkan_invalid_duration: "Choose a length from 1 to 30 whole seconds.",
  flash_vulkan_language_required: "Choose the language of the lyrics.",
  flash_vulkan_text_too_long: "Description and lyrics together may have up to 4,000 bytes. Many letters outside English count twice or more.",
  flash_vulkan_invalid_request: "The Vulkan engine rejected the request. Copy the test report from the Labs window.",
  flash_vulkan_device_unavailable: "The Vulkan engine found no suitable graphics card. Update the graphics driver and try again. If that does not help, copy the test report from the Labs window. It says why the card was rejected.",
  flash_vulkan_model_invalid: "The Vulkan engine rejected the model files. Download or check them again in the Labs window. On Windows the path of the model folder may also be too long.",
  flash_vulkan_model_missing: "The chosen language model or a shared file is missing or damaged. Choose it in the Labs window and download or check it there. The app does not switch to another one by itself.",
  flash_vulkan_output_failed: "The Vulkan engine could not write usable audio. Check the free disk space. The model may also have produced invalid values.",
  flash_vulkan_inference_failed: "The Vulkan engine stopped with an error, possibly because graphics memory ran out. Close other programs or try a shorter song.",
  flash_vulkan_timeout: "The Vulkan engine did not finish within its time limit. This graphics card is probably too slow for it. A shorter song may work.",
  flash_vulkan_crashed: "The Vulkan engine crashed without an explanation. That can happen with this experiment. Copy the test report from the Labs window.",
  flash_vulkan_invalid_answer: "The Vulkan engine finished without a usable result. No song was saved.",
};

const errorsDe: typeof errorsEn = {
  flash_vulkan_unavailable: "Diese Labs-Funktion gibt es nur in Develop-Versionen für Windows und in selbst gebauten Entwicklungsversionen.",
  flash_vulkan_disabled: "Schalte zuerst „ACE Music v1 Flash mit Vulkan“ in den Einstellungen unter Labs ein.",
  flash_vulkan_labs_only: "Dieses Labs-Modell funktioniert nur in seinem Labs-Fenster. Als Standardmodell lässt es sich nicht auswählen.",
  flash_vulkan_unsupported_option: "Die Vulkan-Engine unterstützt eine der gewählten Optionen nicht. Es wurde nichts erzeugt.",
  flash_vulkan_invalid_options: "Prüfe Tempo (ganze Zahlen von 1 bis 300), Tonart und Takt.",
  flash_vulkan_invalid_duration: "Wähle eine Länge von 1 bis 30 ganzen Sekunden.",
  flash_vulkan_language_required: "Wähle die Sprache des Songtexts.",
  flash_vulkan_text_too_long: "Beschreibung und Songtext dürfen zusammen höchstens 4.000 Byte haben. Umlaute zählen doppelt, manche Schriftzeichen drei- oder vierfach.",
  flash_vulkan_invalid_request: "Die Vulkan-Engine hat die Anfrage abgelehnt. Kopiere den Testbericht im Labs-Fenster.",
  flash_vulkan_device_unavailable: "Die Vulkan-Engine hat keine geeignete Grafikkarte gefunden. Aktualisiere den Grafiktreiber und versuche es erneut. Hilft das nicht, kopiere den Testbericht im Labs-Fenster. Darin steht, warum die Karte abgelehnt wurde.",
  flash_vulkan_model_invalid: "Die Vulkan-Engine hat die Modelldateien abgelehnt. Lade oder prüfe sie im Labs-Fenster erneut. Unter Windows kann auch der Pfad zum Modellordner zu lang sein.",
  flash_vulkan_model_missing: "Das gewählte Sprachmodell oder eine gemeinsame Datei fehlt oder ist beschädigt. Wähle es im Labs-Fenster aus und lade oder prüfe es dort. Die App wechselt nicht von selbst zu einem anderen.",
  flash_vulkan_output_failed: "Die Vulkan-Engine konnte kein brauchbares Audio schreiben. Prüfe den freien Speicherplatz. Möglicherweise hat auch das Modell ungültige Werte berechnet.",
  flash_vulkan_inference_failed: "Die Vulkan-Engine hat mit einem Fehler abgebrochen, möglicherweise fehlte Grafikspeicher. Schließe andere Programme oder probiere einen kürzeren Song.",
  flash_vulkan_timeout: "Die Vulkan-Engine wurde im Zeitlimit nicht fertig. Vermutlich ist diese Grafikkarte zu langsam. Probiere einen kürzeren Song.",
  flash_vulkan_crashed: "Die Vulkan-Engine ist ohne Erklärung abgestürzt. Bei diesem Experiment kann das vorkommen. Kopiere den Testbericht im Labs-Fenster.",
  flash_vulkan_invalid_answer: "Die Vulkan-Engine hat kein brauchbares Ergebnis geliefert. Es wurde kein Song gespeichert.",
};

// Like the other Flash texts, these exist in English and German; other languages show English.
for (const messages of Object.values(I18N)) Object.assign(messages, errorsEn);
Object.assign(I18N.de, errorsDe);

const en: LabsEngineText = {
  title: "ACE Music v1 Flash with Vulkan",
  notice: "This engine has never been tested on a real Windows graphics card. It can crash, stop halfway or produce noise instead of music. How much graphics memory it needs is unknown.",
  origin: "It comes from the open-source project OpenNativeEngines, not from ACE Music. Every song runs in its own process on this computer, without a background service or network access.",
  engine_missing: "This version of the app was built without the engine. The documentation (docs/ace-music-flash-vulkan.md) describes how to build it for a development build.",
  model_missing: (size: string) => `The official model files still have to be downloaded: ${size}. Files you already have are reused.`,
  plan_hint: "Tempo, key and meter are guidance. The model may deviate from them.",
  queued: "The song is in the queue. You will find it in the library, where you can also cancel it. While it runs, the app only shows the elapsed time, because the engine does not report how far it is. It can take many minutes.",
};

const de: LabsEngineText = {
  title: "ACE Music v1 Flash mit Vulkan",
  notice: "Diese Engine wurde noch nie auf einer echten Windows-Grafikkarte geprüft. Sie kann abstürzen, mittendrin abbrechen oder statt Musik nur Rauschen erzeugen. Wie viel Grafikspeicher sie braucht, ist unbekannt.",
  origin: "Sie stammt vom Open-Source-Projekt OpenNativeEngines, nicht von ACE Music. Jeder Song läuft in einem eigenen Prozess auf diesem Computer, ohne Hintergrunddienst und ohne Netzwerkzugriff.",
  engine_missing: "Diese Version der App wurde ohne die Engine gebaut. Wie du sie für eine Entwicklungsversion baust, steht in der Dokumentation (docs/ace-music-flash-vulkan.md).",
  model_missing: size => `Die offiziellen Modelldateien müssen noch geladen werden: ${size}. Vorhandene Dateien werden wiederverwendet.`,
  plan_hint: "Tempo, Tonart und Takt sind Vorgaben, von denen das Modell abweichen kann.",
  queued: "Der Song ist in der Warteschlange. Du findest ihn in der Mediathek und kannst ihn dort auch abbrechen. Während er läuft, zeigt die App nur die verstrichene Zeit, weil die Engine nicht meldet, wie weit sie ist. Das kann viele Minuten dauern.",
};

export const flashVulkanText = { en, de };

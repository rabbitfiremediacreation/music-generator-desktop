import { I18N } from "../i18n.js";
import type { LabsEngineText } from "./messages";

const errorsEn = {
  acemusic_cpp_unavailable: "This Labs feature exists only in Develop builds for Windows and Linux and in development builds you compile yourself.",
  acemusic_cpp_disabled: "Turn on “ACE Music v1 Flash with acemusic.cpp” in Settings under Labs first.",
  acemusic_cpp_labs_only: "This Labs model works only in its Labs window. It cannot become the default model.",
  acemusic_cpp_unsupported_option: "This Labs feature does not support one of the chosen options, such as a score, cover, LoRA, retake or extension. Nothing was generated.",
  acemusic_cpp_invalid_options: "Check tempo (whole numbers from 1 to 300), key, meter and language.",
  acemusic_cpp_invalid_duration: "Choose a length from 5 to 600 whole seconds.",
  acemusic_cpp_text_too_long: "Description and lyrics together may have up to 4,000 characters and 8 KiB. Chinese, Japanese and Korean characters usually take three bytes, so about 2,700 of them fit.",
  acemusic_cpp_device_unavailable: "acemusic.cpp found no graphics card with Vulkan. Update the graphics driver and try again. If that does not help, copy the test report from the Labs window.",
  acemusic_cpp_model_invalid: "acemusic.cpp could not load the model files. Check them again in the Labs window.",
  acemusic_cpp_model_missing: "The chosen weights are missing or damaged. Choose them in the Labs window and download or check them there. The app does not switch to others by itself.",
  acemusic_cpp_out_of_memory: "The graphics card ran out of memory. Close other programs, turn on Low VRAM, choose smaller weights or try a shorter song.",
  acemusic_cpp_inference_failed: "acemusic.cpp stopped with an error or crashed. That can happen with this experiment. Copy the test report from the Labs window.",
  acemusic_cpp_invalid_answer: "acemusic.cpp finished without a usable result. No song was saved.",
  acemusic_cpp_timeout: "acemusic.cpp did not finish within its time limit. This graphics card is probably too slow for it. A shorter song may work.",
};

const errorsDe: typeof errorsEn = {
  acemusic_cpp_unavailable: "Diese Labs-Funktion gibt es nur in Develop-Versionen für Windows und Linux und in selbst gebauten Entwicklungsversionen.",
  acemusic_cpp_disabled: "Schalte zuerst „ACE Music v1 Flash mit acemusic.cpp“ in den Einstellungen unter Labs ein.",
  acemusic_cpp_labs_only: "Dieses Labs-Modell funktioniert nur in seinem Labs-Fenster. Als Standardmodell lässt es sich nicht auswählen.",
  acemusic_cpp_unsupported_option: "Diese Labs-Funktion unterstützt eine der gewählten Optionen nicht, zum Beispiel Partitur, Cover, LoRA, Retake oder Verlängern. Es wurde nichts erzeugt.",
  acemusic_cpp_invalid_options: "Prüfe Tempo (ganze Zahlen von 1 bis 300), Tonart, Takt und Sprache.",
  acemusic_cpp_invalid_duration: "Wähle eine Länge von 5 bis 600 ganzen Sekunden.",
  acemusic_cpp_text_too_long: "Beschreibung und Songtext dürfen zusammen höchstens 4.000 Zeichen und 8 KiB haben. Chinesische, japanische und koreanische Zeichen belegen meist drei Byte, davon passen also rund 2.700.",
  acemusic_cpp_device_unavailable: "acemusic.cpp hat keine Grafikkarte mit Vulkan gefunden. Aktualisiere den Grafiktreiber und versuche es erneut. Hilft das nicht, kopiere den Testbericht im Labs-Fenster.",
  acemusic_cpp_model_invalid: "acemusic.cpp konnte die Modelldateien nicht laden. Prüfe sie im Labs-Fenster erneut.",
  acemusic_cpp_model_missing: "Die gewählten Gewichte fehlen oder sind beschädigt. Wähle sie im Labs-Fenster aus und lade oder prüfe sie dort. Die App wechselt nicht von selbst zu anderen.",
  acemusic_cpp_out_of_memory: "Der Grafikspeicher hat nicht gereicht. Schließe andere Programme, schalte Low VRAM ein, wähle kleinere Gewichte oder probiere einen kürzeren Song.",
  acemusic_cpp_inference_failed: "acemusic.cpp hat mit einem Fehler abgebrochen oder ist abgestürzt. Bei diesem Experiment kann das vorkommen. Kopiere den Testbericht im Labs-Fenster.",
  acemusic_cpp_invalid_answer: "acemusic.cpp hat kein brauchbares Ergebnis geliefert. Es wurde kein Song gespeichert.",
  acemusic_cpp_timeout: "acemusic.cpp wurde im Zeitlimit nicht fertig. Vermutlich ist diese Grafikkarte zu langsam. Probiere einen kürzeren Song.",
};

// Like the other Flash texts, these exist in English and German; other languages show English.
for (const messages of Object.values(I18N)) Object.assign(messages, errorsEn);
Object.assign(I18N.de, errorsDe);

const en: LabsEngineText = {
  title: "ACE Music v1 Flash with acemusic.cpp",
  notice: "We have not tested this engine on real Windows or Linux graphics cards yet. It can crash, stop halfway or produce noise instead of music. How much graphics memory it needs is unknown.",
  origin: "acemusic.cpp is an open-source project by Serveurperso, not by ACE Music. Every song runs in its own process on this computer, without a background service or network access.",
  engine_missing: "This version of the app was built without the engine. The documentation (docs/ace-music-flash-acemusic-cpp.md) describes how to build it for a development build.",
  model_missing: size => `The adapted weights still have to be downloaded: ${size}. Files you already have are reused.`,
  plan_hint: "The model follows a tempo, key, meter and language you choose. It decides whatever is set to automatic.",
  queued: "The song is in the queue. You will find it in the library, where you can follow its progress and cancel it. It can take many minutes.",
};

const de: LabsEngineText = {
  title: "ACE Music v1 Flash mit acemusic.cpp",
  notice: "Wir haben diese Engine noch nicht auf echten Windows- oder Linux-Grafikkarten geprüft. Sie kann abstürzen, mittendrin abbrechen oder statt Musik nur Rauschen erzeugen. Wie viel Grafikspeicher sie braucht, ist unbekannt.",
  origin: "acemusic.cpp ist ein Open-Source-Projekt von Serveurperso, nicht von ACE Music. Jeder Song läuft in einem eigenen Prozess auf diesem Computer, ohne Hintergrunddienst und ohne Netzwerkzugriff.",
  engine_missing: "Diese Version der App wurde ohne die Engine gebaut. Wie du sie für eine Entwicklungsversion baust, steht in der Dokumentation (docs/ace-music-flash-acemusic-cpp.md).",
  model_missing: size => `Die angepassten Gewichte müssen noch geladen werden: ${size}. Vorhandene Dateien werden wiederverwendet.`,
  plan_hint: "Tempo, Tonart, Takt und Sprache gibst du dem Modell vor. Was auf Automatisch steht, entscheidet es selbst.",
  queued: "Der Song ist in der Warteschlange. Du findest ihn in der Mediathek, siehst dort den Fortschritt und kannst ihn abbrechen. Das kann viele Minuten dauern.",
};

export const acemusicCppText = { en, de };

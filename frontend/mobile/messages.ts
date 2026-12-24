import type { JobProgress } from "../types";

const en = {
  audioPermission: "Do you own this recording or have permission to use it for audio analysis?",
  analyzeRecording: "Analyze recording",
  remainingTime: "Remaining",
  analyzeYue2Hint: "Use an audio file to add style tags and tempo to your YuE2 draft. Up to 60 MB.",
  clipDescription: "Description", clipDescriptionHint: "Swung boom bap drum loop with ghost notes", clipBars: "Bars (4/4)", clipBpm: "BPM", clipTooLong: "Use fewer bars or a faster tempo to stay within {limit} seconds.",
  midiGenerate: "Generate MIDI on computer", midiPrompt: "A slow piano waltz in A minor with a cello melody", midiDownload: "Download MIDI",
  downloadFormat: "Download format", downloadOriginal: "Without conversion",
  durationLimit: "Maximum length (seconds)", styleTags: "Style tags", styleDescription: "Style description", seed: "Seed", profileUnavailable: "Verify the models and the selected profile on your computer.",
  flashLicense: "ACE Music v1 Flash needs your agreement to its license. Choose the model in the desktop app on your computer and review the license there.",
  descriptionTooLong: "Description and style together are too long for this model. Shorten them.",
  negativeTooLong: "The negative prompt is too long for this model. Shorten it.",
  extendInvalid: "ACE-Step could not generate a usable continuation. Try again with a different seed.",
  extendSilent: "ACE-Step returned only silence for the new part. Please report this error with your graphics card and app version.",
  extendSilentOlderGpu: "ACE-Step returned only silence for the new part. In the desktop app, turn on support for older or smaller graphics cards under Settings → Labs and try again. If the part stays silent, report this error with your graphics card and app version.",
  profileDesktopReference: "Choose a reference recording and start the remix in the desktop app.",
  promptStyleCombinedHint: "Prompt and style tags are sent to the model as one description.",
  stableAudioPromptLimitHint: "Stable Audio 3 reads up to 256 tokens of prompt and style combined. Text after that limit is ignored during generation.",
  randomPrompt: "Roll a random prompt",
  ignoreRecommendedDuration: "Ignore recommended maximum length",
  extendedDurationHint: "Up to 15 minutes. Longer requests are rendered in sections and joined into one WAV.",
  styleDescriptionHint: "Describe the sound you want to hear.", styleTagsHint: "Separate style tags with commas.",
  remote: "REMOTE", subtitle: "Your music. From your phone.", library: "Library", create: "Create", connection: "Connection", connected: "Connected to your computer", connect: "Connect", key: "Access key", pair: "Tap “Scan QR code” and point the camera at the iPhone app code in your desktop settings, or enter the access key shown there.", remember: "Remember the key on this device", disconnect: "Disconnect", expired: "The key is no longer valid. Scan the new iPhone app code on your computer or enter the new access key.", unavailable: "Cannot reach your computer. Keep the desktop app awake and phone access switched on, then retry.", retry: "Retry", loading: "Loading…", search: "Search songs", favorites: "Favorites", all: "All songs", unsorted: "Unsorted", noSongs: "No songs here yet", noSongsHint: "Create your first song or try another filter.", play: "Play", download: "Download", favorite: "Favorite", move: "Move to folder", newFolder: "New folder", folderName: "Folder name", save: "Save", cancel: "Cancel", queue: "Queue", idle: "Ready for a new idea", queued: "waiting", working: "Creating music", separating: "Separating stems", exporting: "Exporting mix", title: "Title", titleHint: "Optional · an automatic title will be created", prompt: "Your idea", promptHint: "A quiet piano song for a rainy evening…", style: "Style", styleHint: "Warm piano, soft strings, cinematic", lyrics: "Lyrics", instrumental: "Instrumental", duration: "Length (seconds)", bpm: "BPM · 0 = auto", variants: "Versions", folder: "Folder", generate: "Generate on computer", generateHint: "Uses the models and generation settings selected in the desktop app.", sent: "Your song is in the queue.", install: "Install web app", installIos: "On iPhone: Share → Add to Home Screen. On Android: use the browser’s install menu.", offline: "Offline — reconnect to your computer to control it.", language: "Language", done: "Ready", error: "Error", cancelled: "Cancelled", running: "Creating", seconds: "s", playing: "Now playing", closePlayer: "Close player", downloadReady: "Download prepared", analyze: "Use an audio idea", analyzeHint: "Upload an audio file to fill the idea and lyrics. Up to 60 MB.", analyzeBusy: "Analyzing audio…", analyzed: "Audio idea analyzed. Review the fields before generating.", fileTooLarge: "The audio file is larger than 60 MB.", fileType: "Choose a WAV, MP3, FLAC, M4A or Ogg Vorbis file.", storageDenied: "This browser could not remember the key. The connection works for this session.", keyTip: "Anyone with this key can use phone access. Only remember it on your own device.", clearSearch: "Clear search", update: "Refresh", stopped: "Connection ended", installTitle: "Keep Music Generator on your home screen", pause: "Pause", dismiss: "Dismiss", noConnection: "Connect to your computer", progress: "Progress", scan: "Scan QR code", scanHint: "Point the camera at the iPhone app code in your desktop settings.", scanOpening: "Starting camera…", scanCancel: "Cancel scanning", scanDenied: "Camera access was denied. Allow it in your browser settings or enter the access key.", scanUnavailable: "The camera is unavailable. Close other camera apps or enter the access key.", scanUnsupported: "This browser cannot scan with the camera. Enter the access key from your desktop settings.", scanHttp: "To scan here, first open the trusted HTTPS web app.", scanInvalid: "This QR code does not contain a Music Generator access key. Scan the iPhone app code in your desktop settings.", scanLink: "Access key from the desktop settings", scanRemember: "A scanned connection is remembered on this device. You can turn this off under Connection."
};
const de: Record<keyof typeof en, string> = {
  audioPermission: "Gehört dir diese Aufnahme oder hast du die Erlaubnis, sie für die Audioanalyse zu verwenden?",
  analyzeRecording: "Aufnahme analysieren",
  remainingTime: "Restzeit",
  analyzeYue2Hint: "Übernimm Stil-Tags und Tempo aus einer Audiodatei in deinen YuE2-Entwurf. Bis 60 MB.",
  clipDescription: "Beschreibung", clipDescriptionHint: "Boom-Bap-Drumloop mit Swing und Ghost Notes", clipBars: "Takte (4/4)", clipBpm: "BPM", clipTooLong: "Wähle weniger Takte oder ein höheres Tempo für maximal {limit} Sekunden.",
  midiGenerate: "MIDI am Rechner generieren", midiPrompt: "A slow piano waltz in A minor with a cello melody", midiDownload: "MIDI herunterladen",
  downloadFormat: "Downloadformat", downloadOriginal: "Ohne Umwandlung",
  durationLimit: "Maximale Länge (Sekunden)", styleTags: "Stil-Tags", styleDescription: "Stilbeschreibung", seed: "Seed", profileUnavailable: "Prüfe die Modelle und das gewählte Profil auf deinem Rechner.",
  flashLicense: "ACE Music v1 Flash braucht deine Zustimmung zur Lizenz. Wähle das Modell in der Desktop-App auf deinem Rechner und prüfe die Lizenz dort.",
  descriptionTooLong: "Beschreibung und Stil sind zusammen zu lang für dieses Modell. Kürze sie.",
  negativeTooLong: "Der Negativprompt ist zu lang für dieses Modell. Kürze ihn.",
  extendInvalid: "ACE-Step konnte keine passende Fortsetzung erzeugen. Versuche es mit einem anderen Seed.",
  extendSilent: "ACE-Step hat für den neuen Teil nur Stille geliefert. Bitte melde diesen Fehler mit Grafikkarte und App-Version.",
  extendSilentOlderGpu: "ACE-Step hat für den neuen Teil nur Stille geliefert. Schalte in der Desktop-App unter Einstellungen → Labs die Unterstützung für ältere oder kleinere Grafikkarten ein und versuche es noch einmal. Bleibt der Teil stumm, melde den Fehler mit Grafikkarte und App-Version.",
  profileDesktopReference: "Wähle die Referenzaufnahme in der Desktop-App aus und starte dort den Remix.",
  promptStyleCombinedHint: "Prompt und Stil-Tags werden als eine Beschreibung ans Modell gesendet.",
  stableAudioPromptLimitHint: "Stable Audio 3 liest aus Prompt und Stil zusammen bis zu 256 Tokens. Text danach bleibt bei der Generierung unberücksichtigt.",
  randomPrompt: "Zufälligen Prompt würfeln",
  ignoreRecommendedDuration: "Empfohlene Maximallänge ignorieren",
  extendedDurationHint: "Bis zu 15 Minuten. Längere Aufträge werden in Abschnitten gerendert und zu einer WAV verbunden.",
  styleDescriptionHint: "Beschreibe, wie der Song klingen soll.", styleTagsHint: "Stil-Tags durch Kommas trennen.",
  remote: "FERNSTEUERUNG", subtitle: "Deine Musik. Auf deinem Handy.", library: "Bibliothek", create: "Erstellen", connection: "Verbindung", connected: "Mit deinem Rechner verbunden", connect: "Verbinden", key: "Zugangsschlüssel", pair: "Tippe auf „QR-Code scannen“ und richte die Kamera auf den iPhone-App-Code in den Desktop-Einstellungen, oder trage den dort angezeigten Zugangsschlüssel ein.", remember: "Schlüssel auf diesem Gerät merken", disconnect: "Verbindung trennen", expired: "Der Schlüssel ist nicht mehr gültig. Scanne den neuen iPhone-App-Code am Rechner oder trage den neuen Zugangsschlüssel ein.", unavailable: "Dein Rechner ist nicht erreichbar. Lass die Desktop-App wach und den Handy-Zugriff eingeschaltet. Versuche es dann erneut.", retry: "Erneut versuchen", loading: "Wird geladen…", search: "Songs suchen", favorites: "Favoriten", all: "Alle Songs", unsorted: "Unsortiert", noSongs: "Hier ist noch keine Musik", noSongsHint: "Erstelle deinen ersten Song oder ändere den Filter.", play: "Abspielen", download: "Herunterladen", favorite: "Favorit", move: "In Ordner verschieben", newFolder: "Neuer Ordner", folderName: "Ordnername", save: "Speichern", cancel: "Abbrechen", queue: "Warteschlange", idle: "Bereit für eine neue Idee", queued: "warten", working: "Musik entsteht", separating: "Spuren werden getrennt", exporting: "Mix wird exportiert", title: "Titel", titleHint: "Optional · ein Titel wird automatisch erstellt", prompt: "Deine Idee", promptHint: "Ein ruhiger Piano-Song für einen regnerischen Abend…", style: "Stil", styleHint: "Warmes Piano, sanfte Streicher, filmisch", lyrics: "Lyrics", instrumental: "Instrumental", duration: "Länge (Sekunden)", bpm: "BPM · 0 = automatisch", variants: "Versionen", folder: "Ordner", generate: "Am Rechner generieren", generateHint: "Verwendet die Modelle und Generierungseinstellungen der Desktop-App.", sent: "Dein Song ist in der Warteschlange.", install: "Web-App installieren", installIos: "Am iPhone: Teilen → Zum Home-Bildschirm. Unter Android: Installieren im Browsermenü wählen.", offline: "Offline — verbinde dich wieder mit deinem Rechner.", language: "Sprache", done: "Fertig", error: "Fehler", cancelled: "Abgebrochen", running: "Wird erstellt", seconds: "s", playing: "Läuft gerade", closePlayer: "Player schließen", downloadReady: "Download vorbereitet", analyze: "Audio-Idee übernehmen", analyzeHint: "Lade eine Audiodatei hoch, um Idee und Lyrics zu übernehmen. Bis 60 MB.", analyzeBusy: "Audio wird analysiert…", analyzed: "Audio-Idee analysiert. Prüfe die Felder vor dem Generieren.", fileTooLarge: "Die Audiodatei ist größer als 60 MB.", fileType: "Wähle eine WAV-, MP3-, FLAC-, M4A- oder Ogg-Vorbis-Datei.", storageDenied: "Der Browser konnte sich den Schlüssel nicht merken. Die Verbindung gilt für diese Sitzung.", keyTip: "Wer diesen Schlüssel kennt, kann den Handy-Zugriff nutzen. Merke ihn dir nur auf deinem eigenen Gerät.", clearSearch: "Suche löschen", update: "Aktualisieren", stopped: "Verbindung beendet", installTitle: "Music Generator auf deinem Home-Bildschirm", pause: "Pause", dismiss: "Schließen", noConnection: "Mit deinem Rechner verbinden", progress: "Fortschritt", scan: "QR-Code scannen", scanHint: "Richte die Kamera auf den iPhone-App-Code in den Desktop-Einstellungen.", scanOpening: "Kamera wird gestartet…", scanCancel: "Scannen abbrechen", scanDenied: "Der Kamerazugriff wurde abgelehnt. Erlaube ihn in den Browser-Einstellungen oder trage den Zugangsschlüssel ein.", scanUnavailable: "Die Kamera ist nicht verfügbar. Schließe andere Kamera-Apps oder trage den Zugangsschlüssel ein.", scanUnsupported: "Dieser Browser kann nicht mit der Kamera scannen. Trage den Zugangsschlüssel aus den Desktop-Einstellungen ein.", scanHttp: "Zum Scannen hier zuerst die vertrauenswürdige HTTPS-Web-App öffnen.", scanInvalid: "Dieser QR-Code enthält keinen Music-Generator-Zugangsschlüssel. Scanne den iPhone-App-Code in den Desktop-Einstellungen.", scanLink: "Zugangsschlüssel aus den Desktop-Einstellungen", scanRemember: "Eine gescannte Verbindung wird auf diesem Gerät gemerkt. Das kannst du unter Verbindung ausschalten."
};
export type Message = keyof typeof en;
export type Language = "de" | "en";
export const messages = { de, en };

export const generationPhases: Record<Language, Record<JobProgress["phase"], string>> = {
  en: {
    starting: "Starting", loading: "Loading model", generation: "Generating music", planning: "Score planning",
    lm: "Preparing music", synth: "Synthesizing", dit: "Generating audio", vae: "Decoding audio",
    saving: "Saving audio", saving_midi: "Saving MIDI", title: "Creating title", title_download: "Downloading title model",
    cover_art: "Generating cover art",
    complete: "Song ready",
  },
  de: {
    starting: "Wird gestartet", loading: "Modell wird geladen", generation: "Musik wird generiert", planning: "Partiturplanung",
    lm: "Musik wird vorbereitet", synth: "Synthese läuft", dit: "Audio wird erzeugt", vae: "Audio wird dekodiert",
    saving: "Audio wird gespeichert", saving_midi: "MIDI wird gespeichert", title: "Titel wird erstellt", title_download: "Titelmodell wird geladen",
    cover_art: "Cover-Art wird erzeugt",
    complete: "Song fertig",
  },
};

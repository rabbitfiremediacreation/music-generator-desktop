import type { ImageMetadata } from "astro";
import createClip from "../../../screenshots/fairydust/clips/create.mp4";
import createPoster from "../../../screenshots/fairydust/clips/create.webp";
import mixClip from "../../../screenshots/fairydust/clips/mix.mp4";
import mixPoster from "../../../screenshots/fairydust/clips/mix.webp";
import offlineClip from "../../../screenshots/fairydust/clips/offline.mp4";
import offlinePoster from "../../../screenshots/fairydust/clips/offline.webp";
import remixClip from "../../../screenshots/fairydust/clips/remix.mp4";
import remixPoster from "../../../screenshots/fairydust/clips/remix.webp";
import themesClip from "../../../screenshots/fairydust/clips/themes.mp4";
import themesPoster from "../../../screenshots/fairydust/clips/themes.webp";
import engines from "../../../screenshots/fairydust/engines.webp";
import mcp from "../../../screenshots/fairydust/mcp.webp";
import type { Locale } from "./releases";

interface FeatureText {
  title: string;
  lead: string;
  points: readonly string[];
  /** Describes the screenshot, or what happens in the clip. */
  alt: string;
  link: { label: string; href: string };
}

type Feature = Record<Locale, FeatureText> & { id: string; name: string; image: ImageMetadata; clip?: string };

const guide = (locale: Locale, page: string) => `${import.meta.env.BASE_URL}${locale}/guides/${page}/`;

export const features: readonly Feature[] = [
  {
    id: "create", name: "Create", image: createPoster, clip: createClip,
    de: {
      title: "Vom Satz zum Song",
      lead: "Beschreibe, was du hören willst. Dein Rechner macht daraus Musik, mit Gesang oder als Instrumental.",
      points: [
        "Gib Prompt, Stil und eigene Lyrics ein oder lass dir vom Würfel etwas vorschlagen.",
        "Erzeuge bis zu zehn Versionen auf einmal und behalte die beste.",
        "Wähle eine Länge zwischen zehn Sekunden und zehn Minuten.",
        "Summ eine Idee ein oder lade eine Aufnahme. Die Analyse schlägt Beschreibung und Tempo vor.",
      ],
      alt: "Im Studio werden Prompt und Stil eingegeben. Nach dem Klick auf Generieren entstehen zwei Songs in der Bibliothek.",
      link: { label: "So entsteht dein erster Song", href: guide("de", "music/first-song") },
    },
    en: {
      title: "From a sentence to a song",
      lead: "Describe what you want to hear. Your computer turns it into music, with vocals or as an instrumental.",
      points: [
        "Enter a prompt, a style and your own lyrics, or let the dice suggest something.",
        "Create up to ten versions at once and keep the best one.",
        "Choose a length between ten seconds and ten minutes.",
        "Hum an idea or load a recording. The analysis suggests a description and tempo.",
      ],
      alt: "A prompt and style are entered in the studio. After clicking Generate, two songs appear in the library. German interface.",
      link: { label: "Create your first song", href: guide("en", "music/first-song") },
    },
  },
  {
    id: "remix", name: "Remix", image: remixPoster, clip: remixClip,
    de: {
      title: "Ein Song, viele Fassungen",
      lead: "Der Song gefällt dir, aber er soll ruhiger klingen? Beschreibe die neue Fassung und lass das Original, wie es ist.",
      points: [
        "Starte mit einem Song aus der Bibliothek oder einer eigenen WAV-Datei.",
        "Ändere Prompt, Stil oder Text für ein neues Arrangement.",
        "Finde alle Fassungen in deiner Bibliothek wieder und vergleiche sie.",
      ],
      alt: "Aus dem Songmenü wird Remix geöffnet und eine akustische Fassung von Night Train beschrieben.",
      link: { label: "So gelingt dein Remix", href: guide("de", "music/remix") },
    },
    en: {
      title: "One song, many versions",
      lead: "You like the song but want it calmer? Describe the new version and leave the original as it is.",
      points: [
        "Start with a song from your library or a WAV file of your own.",
        "Change the prompt, style or lyrics for a new arrangement.",
        "Find every version in your library and compare them.",
      ],
      alt: "Remix is opened from the song menu and an acoustic version of Night Train is described. German interface.",
      link: { label: "How to make a remix", href: guide("en", "music/remix") },
    },
  },
  {
    id: "mix", name: "Multitrack Mix", image: mixPoster, clip: mixClip,
    de: {
      title: "Nimm den Song auseinander",
      lead: "Trenne eine Aufnahme in einzelne Spuren und mische sie so, wie du sie hören willst.",
      points: [
        "Trenne Gesang, Schlagzeug, Bass und Begleitung, auf Wunsch auch Gitarre und Klavier.",
        "Höre Spuren solo und forme sie mit EQ, Kompressor, Panorama und Effekten.",
        "Füge eigene Audiospuren oder KI-Instrumente hinzu.",
        "Exportiere einzelne Spuren, den fertigen Mix oder alles zusammen als ZIP.",
        "Die Trennung läuft auf Apple Silicon, Windows und Linux.",
      ],
      alt: "Der Mixer spielt vier Spuren mit laufenden Pegeln ab. Der Bass wird solo gehört, danach der Gesang stummgeschaltet.",
      link: { label: "So mischst du deine Spuren", href: guide("de", "stems/mixer") },
    },
    en: {
      title: "Take the song apart",
      lead: "Separate a recording into individual tracks and mix them the way you want to hear them.",
      points: [
        "Separate vocals, drums, bass and accompaniment, plus guitar and piano if you like.",
        "Solo tracks and shape them with EQ, compression, panning and effects.",
        "Add audio tracks of your own or AI instruments.",
        "Export individual tracks, the finished mix or everything together as a ZIP.",
        "Separation runs on Apple Silicon, Windows and Linux.",
      ],
      alt: "The mixer plays four tracks with moving level meters. The bass is soloed, then the vocals are muted. German interface.",
      link: { label: "How to mix your stems", href: guide("en", "stems/mixer") },
    },
  },
  {
    id: "themes", name: "Themes", image: themesPoster, clip: themesClip,
    de: {
      title: "Ein Studio, das zu dir passt",
      lead: "Nachts im Bunker oder morgens im Feenwald: Du entscheidest, wie dein Studio aussieht.",
      points: [
        "Wähle aus elf Themes, darunter Feenwald, Triphop, Lofi und Techno Bunker.",
        "Ordne Formular und Bibliothek nebeneinander oder untereinander an.",
        "Nutze die Oberfläche in einer von zwölf Sprachen.",
      ],
      alt: "Das Studio wechselt durch die Themes Classic, Feenwald, Triphop, Lofi und Techno Bunker.",
      link: { label: "Theme, Anordnung und Sprache wählen", href: guide("de", "settings/appearance") },
    },
    en: {
      title: "A studio that suits you",
      lead: "Late nights in the bunker or mornings in the Fairy Forest: you decide what your studio looks like.",
      points: [
        "Choose from eleven themes, including Fairy Forest, Triphop, Lofi and Techno Bunker.",
        "Place the form and library side by side or on top of each other.",
        "Use the interface in one of twelve languages.",
      ],
      alt: "The studio changes through the Classic, Fairy Forest, Triphop, Lofi and Techno Bunker themes. German interface.",
      link: { label: "Choose theme, layout and language", href: guide("en", "settings/appearance") },
    },
  },
  {
    id: "mcp", name: "MCP", image: mcp,
    de: {
      title: "Dein KI-Assistent spielt mit",
      lead: "Verbinde einen MCP-Client mit deinem Studio und steuere es im Gespräch.",
      points: [
        "Lass Songs erzeugen, Spuren trennen, Mischungen speichern und Dateien exportieren.",
        "Sieh jede Aktion auch in der App, denn beide nutzen dieselbe Bibliothek und Warteschlange.",
        "Kopiere die fertige Client-Konfiguration direkt aus den Einstellungen.",
        "Behalte die Kontrolle: MCP ist zunächst aus und durch einen Schlüssel geschützt.",
      ],
      alt: "MCP-Einstellungen mit aktivem Dienst auf diesem Computer und lokaler Verbindungsadresse.",
      link: { label: "MCP einrichten", href: guide("de", "settings/mcp") },
    },
    en: {
      title: "Let your AI assistant play along",
      lead: "Connect an MCP client to your studio and control it in conversation.",
      points: [
        "Have it create songs, separate stems, save mixes and export files.",
        "See every action in the app too, because both share one library and queue.",
        "Copy the ready-made client configuration straight from Settings.",
        "Stay in control: MCP is off by default and protected by an access key.",
      ],
      alt: "MCP settings showing an active service on this computer and its local connection address. German interface.",
      link: { label: "Set up MCP", href: guide("en", "settings/mcp") },
    },
  },
  {
    id: "engines", name: "Multiengine", image: engines,
    de: {
      title: "Für jede Idee das passende Modell",
      lead: "Gesang, Instrumental, Soundeffekt oder MIDI: Installiere nur die Engines und Modelle, die du brauchst.",
      points: [
        "ACE-Step läuft auf macOS, Windows und Linux.",
        "Auf Apple Silicon kommen unter anderem YuE2, HeartMuLa, Stable Audio 3 und Text2midi dazu.",
        "Der Katalog zeigt vor dem Download, wie viel Arbeitsspeicher ein Modell braucht und unter welcher Lizenz es steht.",
        "Unterbrochene Downloads setzt die App fort und prüft die Dateien danach.",
      ],
      alt: "Engine-Verwaltung mit ACE-Step, audio.cpp, YuE2 und PyTorch.",
      link: { label: "Engines und Modelle verwalten", href: guide("de", "settings/models") },
    },
    en: {
      title: "The right model for every idea",
      lead: "Vocals, instrumentals, sound effects or MIDI: install only the engines and models you need.",
      points: [
        "ACE-Step runs on macOS, Windows and Linux.",
        "Apple Silicon adds YuE2, HeartMuLa, Stable Audio 3 and Text2midi, among others.",
        "Before you download, the catalog shows how much memory a model needs and which license applies.",
        "The app resumes interrupted downloads and verifies the files afterwards.",
      ],
      alt: "Engine settings listing ACE-Step, audio.cpp, YuE2 and PyTorch. German interface.",
      link: { label: "Manage engines and models", href: guide("en", "settings/models") },
    },
  },
  {
    id: "offline", name: "100% Offline", image: offlinePoster, clip: offlineClip,
    de: {
      title: "Deine Musik bleibt bei dir",
      lead: "Sind Engines und Modelle eingerichtet, brauchst du kein Internet mehr. Erzeugen, anhören und mischen läuft auf deinem Rechner.",
      points: [
        "Speichere Songs und Modelle in Ordnern, die du selbst wählst.",
        "Halte deine Bibliothek mit Suche, Favoriten und Ordnern übersichtlich.",
        "Exportiere als WAV oder MP3, mit passendem Encoder auch als AAC und Ogg/Opus.",
      ],
      alt: "Night Train wird in der lokalen Bibliothek abgespielt, und die Wiedergabe springt in der Wellenform weiter.",
      link: { label: "Daten sichern und aktualisieren", href: guide("de", "installation/update") },
    },
    en: {
      title: "Your music stays with you",
      lead: "Once your engines and models are set up, you no longer need the internet. Creating, listening and mixing all happen on your computer.",
      points: [
        "Keep songs and models in folders you choose yourself.",
        "Stay organized with search, favorites and folders.",
        "Export as WAV or MP3, or as AAC and Ogg/Opus with a suitable encoder.",
      ],
      alt: "Night Train plays in the local library, and playback jumps ahead in the waveform. German interface.",
      link: { label: "Back up data and update", href: guide("en", "installation/update") },
    },
  },
];

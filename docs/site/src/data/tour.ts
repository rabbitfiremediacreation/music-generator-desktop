import type { ImageMetadata } from "astro";
import createClip from "../../../screenshots/fairydust/clips/create.mp4";
import createPoster from "../../../screenshots/fairydust/clips/create.webp";
import mixClip from "../../../screenshots/fairydust/clips/mix.mp4";
import mixPoster from "../../../screenshots/fairydust/clips/mix.webp";
import remixClip from "../../../screenshots/fairydust/clips/remix.mp4";
import remixPoster from "../../../screenshots/fairydust/clips/remix.webp";
import type { Locale } from "./releases";

export interface FeatureText {
  title: string;
  lead: string;
  points: readonly string[];
  link: { label: string; href: string };
}

export interface Clip {
  source: string;
  poster: ImageMetadata;
  /** Describes what happens in the clip. */
  description: Record<Locale, string>;
}

/** Sections of the product page in order. The name appears in the section navigation. */
type Feature = Record<Locale, FeatureText> & { name: Record<Locale, string> };

const guide = (locale: Locale, page: string) => `${import.meta.env.BASE_URL}${locale}/guides/${page}/`;

export const features = {
  create: {
    name: { de: "Erstellen", en: "Create" },
    de: {
      title: "Vom Satz zum Song",
      lead: "So entsteht ein Song wie Rooftop Season aus dem Video: Satz eintippen, Stil ergänzen, generieren. Dein Rechner macht daraus Musik, mit Gesang oder als Instrumental.",
      points: [
        "Gib Prompt, Stil und eigene Lyrics ein oder lass dir vom Würfel etwas vorschlagen.",
        "Erzeuge bis zu zehn Versionen auf einmal und behalte die beste.",
        "Wähle eine Länge zwischen zehn Sekunden und zehn Minuten.",
        "Summ eine Idee ein oder lade eine Aufnahme. Die Analyse schlägt Beschreibung und Tempo vor.",
        "Lass dir aus bis zu fünf Bildern Musik vorschlagen oder verlängere einen fertigen Song.",
      ],
      link: { label: "So entsteht dein erster Song", href: guide("de", "music/first-song") },
    },
    en: {
      title: "From a sentence to a song",
      lead: "This is how a song like Rooftop Season in the clip is made: type a sentence, add a style, generate. Your computer turns it into music, with vocals or as an instrumental.",
      points: [
        "Enter a prompt, a style and your own lyrics, or let the dice suggest something.",
        "Create up to ten versions at once and keep the best one.",
        "Choose a length between ten seconds and ten minutes.",
        "Hum an idea or load a recording. The analysis suggests a description and tempo.",
        "Get music ideas from up to five images, or extend a finished song.",
      ],
      link: { label: "Create your first song", href: guide("en", "music/first-song") },
    },
  },
  mix: {
    name: { de: "Mischen", en: "Mix" },
    de: {
      title: "Nimm den Song auseinander",
      lead: "Probier den Mixer gleich hier aus: Drück auf Play und schalte einzelne Spuren stumm. In der App geht das mit jeder Aufnahme.",
      points: [
        "Trenne Gesang, Schlagzeug, Bass und Begleitung, auf Wunsch auch Gitarre und Klavier.",
        "Hol mit MVSep Mega 53 bis zu 53 Spuren aus einer Aufnahme, von der Kick bis zum Saxofon.",
        "Höre Spuren solo und forme sie mit EQ, Kompressor, Panorama und Effekten.",
        "Füge eigene Audiospuren oder KI-Instrumente hinzu.",
        "Exportiere einzelne Spuren, den fertigen Mix oder alles zusammen als ZIP.",
        "Die Trennung läuft auf Apple Silicon, Windows und Linux.",
      ],
      link: { label: "So mischst du deine Spuren", href: guide("de", "stems/mixer") },
    },
    en: {
      title: "Take the song apart",
      lead: "Try the mixer right here: press play and mute individual tracks. In the app, this works with any recording.",
      points: [
        "Separate vocals, drums, bass and accompaniment, plus guitar and piano if you like.",
        "Pull up to 53 stems out of a recording with MVSep Mega 53, from the kick to the saxophone.",
        "Solo tracks and shape them with EQ, compression, panning and effects.",
        "Add audio tracks of your own or AI instruments.",
        "Export individual tracks, the finished mix or everything together as a ZIP.",
        "Separation runs on Apple Silicon, Windows and Linux.",
      ],
      link: { label: "How to mix your stems", href: guide("en", "stems/mixer") },
    },
  },
  master: {
    name: { de: "Mastern", en: "Master" },
    de: {
      title: "Gib ihm den letzten Schliff",
      lead: "Hör selbst: Drück auf Play und wechsle zwischen Original und Master. Beide sind gleich laut, es zählt also nur der Klang.",
      points: [
        "Neu in 0.5.0: Mastere fertige Songs mit den Presets Ausgewogen, Druckvoll, Warm oder Klar.",
        "Bearbeite den ganzen Song oder seine getrennten Spuren, zum Beispiel für etwas mehr Gesang.",
        "Der Spektralfilter senkt schmale Resonanzen und scharfe Höhen ab. Im Mixer glättet er auch einzelne Spuren.",
        "Der Maximizer macht den Master lauter, im Mixer den ganzen Mix.",
        "Das Original bleibt erhalten. Du kannst jederzeit dorthin zurück.",
      ],
      link: { label: "So masterst du deinen Song", href: guide("de", "library/mastering") },
    },
    en: {
      title: "Give it the final polish",
      lead: "Hear for yourself: press play and switch between original and master. Both are equally loud, so only the sound counts.",
      points: [
        "New in 0.5.0: master finished songs with the presets Balanced, Punchy, Warm or Clear.",
        "Work on the whole song or on its separated tracks, for example to bring up the vocals a little.",
        "The spectral filter lowers narrow resonances and harsh highs. In the mixer it also smooths single tracks.",
        "The maximizer makes the master louder, and in the mixer the whole mix.",
        "The original is always kept. You can go back to it at any time.",
      ],
      link: { label: "How to master your song", href: guide("en", "library/mastering") },
    },
  },
  remix: {
    name: { de: "Remix", en: "Remix" },
    de: {
      title: "Ein Song, viele Fassungen",
      lead: "Der Song gefällt dir, aber er soll ruhiger klingen? Beschreibe die neue Fassung und lass das Original, wie es ist.",
      points: [
        "Starte mit einem Song aus der Bibliothek oder einer eigenen WAV-Datei.",
        "Ändere Prompt, Stil oder Text für ein neues Arrangement.",
        "Finde alle Fassungen in deiner Bibliothek wieder und vergleiche sie.",
      ],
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
      link: { label: "How to make a remix", href: guide("en", "music/remix") },
    },
  },
  themes: {
    name: { de: "Themes", en: "Themes" },
    de: {
      title: "Ein Studio, das zu dir passt",
      lead: "Im Archiv steht jeder Brief für einen Song. Bei Regen liegt die Halle im Mondlicht. Am Morgen verschwinden die Kabel und zwischen den Regalen blühen Blumen.",
      points: [
        "In der Vorschau für 0.6.0 reagiert der Observer auf deine Eingaben und auf Musik.",
        "Wähle ein eigenes Bild, und das Studio übernimmt seine Farben.",
        "Ordne Formular und Bibliothek nebeneinander oder untereinander an.",
        "Nutze die Oberfläche in einer von zwölf Sprachen.",
      ],
      link: { label: "Theme, Anordnung und Sprache wählen", href: guide("de", "settings/appearance") },
    },
    en: {
      title: "A studio that suits you",
      lead: "Each letter in the archive holds a song. Moonlight fills the hall in the rain. In the morning, the cables disappear and flowers bloom among the shelves.",
      points: [
        "In the 0.6.0 preview, the Observer responds to your typing and your music.",
        "Pick an image of your own and the studio takes on its colors.",
        "Place the form and library side by side or on top of each other.",
        "Use the interface in one of twelve languages.",
      ],
      link: { label: "Choose theme, layout and language", href: guide("en", "settings/appearance") },
    },
  },
  mcp: {
    name: { de: "MCP", en: "MCP" },
    de: {
      title: "Dein KI-Assistent spielt mit",
      lead: "Verbinde einen MCP-Client mit deinem Studio und steuere es im Gespräch.",
      points: [
        "Lass Songs erzeugen, Spuren trennen, Mischungen speichern und Dateien exportieren.",
        "Sieh jede Aktion auch in der App, denn beide nutzen dieselbe Bibliothek und Warteschlange.",
        "Kopiere die fertige Client-Konfiguration direkt aus den Einstellungen.",
        "Behalte die Kontrolle: MCP ist zunächst aus und durch einen Schlüssel geschützt.",
      ],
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
      link: { label: "Set up MCP", href: guide("en", "settings/mcp") },
    },
  },
  engines: {
    name: { de: "Engines", en: "Engines" },
    de: {
      title: "Für jede Idee das passende Modell",
      lead: "Gesang, Instrumental, Soundeffekt oder MIDI: Installiere nur die Engines und Modelle, die du brauchst.",
      points: [
        "ACE-Step läuft auf macOS, Windows und Linux.",
        "Neu in 0.5.0: ACE Music v1 Flash von ACE Music, optional und lokal, vorerst für Mac und Linux. Auf echten NVIDIA-Karten ist es noch nicht getestet.",
        "YuE2, HeartMuLa, Stable Audio 3 und Text2midi laufen auch unter Windows und Linux. Dort sind sie noch nicht auf echten Grafikkarten getestet.",
        "Lenke den Klang vieler Modelle mit LoRAs.",
        "Der Katalog zeigt vor dem Download, wie viel Arbeitsspeicher ein Modell braucht und unter welcher Lizenz es steht.",
        "Die App ist Open Source. Für die Modelle gelten eigene Lizenzen, manche erlauben nur nichtkommerzielle Nutzung.",
        "Unterbrochene Downloads setzt die App fort und prüft die Dateien danach.",
      ],
      link: { label: "Engines und Modelle verwalten", href: guide("de", "settings/models") },
    },
    en: {
      title: "The right model for every idea",
      lead: "Vocals, instrumentals, sound effects or MIDI: install only the engines and models you need.",
      points: [
        "ACE-Step runs on macOS, Windows and Linux.",
        "New in 0.5.0: ACE Music v1 Flash by ACE Music, optional and local, for now on Mac and Linux. It has not been tested on real NVIDIA cards yet.",
        "YuE2, HeartMuLa, Stable Audio 3 and Text2midi also run on Windows and Linux. They have not been tested on real graphics cards there yet.",
        "Steer the sound of many models with LoRAs.",
        "Before you download, the catalog shows how much memory a model needs and which license applies.",
        "The app is open source. The models have their own licenses, and some allow noncommercial use only.",
        "The app resumes interrupted downloads and verifies the files afterwards.",
      ],
      link: { label: "Manage engines and models", href: guide("en", "settings/models") },
    },
  },
  offline: {
    name: { de: "Offline", en: "Offline" },
    de: {
      title: "Ohne Netz spielt die Musik weiter",
      lead: "Sind Engines und Modelle eingerichtet, läuft alles auf deinem Rechner: erzeugen, anhören und mischen.",
      points: [
        "Speichere Songs und Modelle in Ordnern, die du selbst wählst.",
        "Halte deine Bibliothek mit Suche, Favoriten und Ordnern übersichtlich.",
        "Exportiere als WAV oder MP3, mit passendem Encoder auch als AAC und Ogg/Opus.",
      ],
      link: { label: "Daten sichern und aktualisieren", href: guide("de", "installation/update") },
    },
    en: {
      title: "The music plays on without a network",
      lead: "Once your engines and models are set up, everything runs on your computer: creating, listening and mixing.",
      points: [
        "Keep songs and models in folders you choose yourself.",
        "Stay organized with search, favorites and folders.",
        "Export as WAV or MP3, or as AAC and Ogg/Opus with a suitable encoder.",
      ],
      link: { label: "Back up data and update", href: guide("en", "installation/update") },
    },
  },
} satisfies Record<string, Feature>;

export type FeatureId = keyof typeof features;

export const clips = {
  create: { source: createClip, poster: createPoster, description: {
    de: "Im Studio werden Prompt und Stil eingegeben. Nach dem Klick auf Generieren entstehen zwei Songs in der Bibliothek.",
    en: "A prompt and style are entered in the studio. After clicking Generate, two songs appear in the library. German interface.",
  } },
  mix: { source: mixClip, poster: mixPoster, description: {
    de: "Der Mixer spielt drei Spuren mit laufenden Pegeln ab. Der Bass wird solo gehört, danach das Klavier stummgeschaltet.",
    en: "The mixer plays three tracks with moving level meters. The bass is soloed, then the piano is muted. German interface.",
  } },
  remix: { source: remixClip, poster: remixPoster, description: {
    de: "Aus dem Songmenü wird Remix geöffnet und eine akustische Fassung von Rooftop Season beschrieben.",
    en: "Remix is opened from the song menu and an acoustic version of Rooftop Season is described. German interface.",
  } },
} satisfies Record<string, Clip>;

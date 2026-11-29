import create from "../../../screenshots/fairydust/create.webp";
import remix from "../../../screenshots/fairydust/remix.webp";
import mix from "../../../screenshots/fairydust/mix.webp";
import themes from "../../../screenshots/fairydust/feenwald.webp";
import mcp from "../../../screenshots/fairydust/mcp.webp";
import engines from "../../../screenshots/fairydust/engines.webp";
import offline from "../../../screenshots/fairydust/offline.webp";

export const features = [
  { id: "create", title: "Create", image: create,
    de: ["Beschreibe, wie dein Song klingen soll. Wähle Stil, Länge und eigene Lyrics oder lass ein Instrumental entstehen. Varianten landen gemeinsam in deiner Bibliothek.", "Create mit Jazz-Prompt, Stil-Tags und zwei Songs in der Bibliothek."],
    en: ["Describe the sound, choose a style and length, then add lyrics or make an instrumental. Compare the variations in your library.", "Create with a jazz prompt, style tags and two songs in the library."] },
  { id: "remix", title: "Remix", image: remix,
    de: ["Öffne einen Song aus der Bibliothek in Remix oder lade eine WAV-Datei. Gib dem Stück mit einem neuen Prompt, Stil oder Gesang eine zweite Fassung.", "Remix mit Night Train als Quelle und einem Prompt für eine akustische Fassung."],
    en: ["Open a library song in Remix or load a WAV file. Give it a new arrangement with a different prompt, style or vocal direction.", "Remix with Night Train as the source and a prompt for an acoustic arrangement."] },
  { id: "mix", title: "Multitrack Mix", image: mix,
    de: ["Trenne einen Titel mit Demucs in Spuren. Höre Bass und Schlagzeug solo, verteile die Instrumente im Panorama und exportiere deinen Mix.", "Vier Kanalzüge für Schlagzeug, Bass, Begleitung und Gesang neben dem Master-Fader."],
    en: ["Separate a track into stems with Demucs. Solo the bass and drums, place instruments in the stereo field and export your mix.", "Four channel strips for drums, bass, accompaniment and vocals alongside the master fader."] },
  { id: "themes", title: "Themes", image: themes,
    de: ["Unter Einstellungen → Darstellung kannst du das Studio umgestalten. Hier siehst du Feenwald, das Release-Theme von 0.3.0, mit Waldteich und Glühwürmchen.", "Das Studio im Theme Feenwald mit Lichtpunkten, Waldteich und Rehkitz."],
    en: ["Use Settings → Appearance to change the look of the studio. This is Feenwald (Fairy Forest), the 0.3.0 release theme, with a woodland pond and fireflies.", "The studio in Fairy Forest with points of light, a woodland pond and a fawn."] },
  { id: "mcp", title: "MCP", image: mcp,
    de: ["Verbinde einen MCP-Client mit deinem Studio. Er kann Songs anfordern, die Warteschlange prüfen und mit deiner Bibliothek arbeiten. Die Verbindung aktivierst du in den Einstellungen.", "MCP-Einstellungen mit aktivem Dienst auf diesem Computer und lokaler Verbindungsadresse."],
    en: ["Connect an MCP client to your studio to request songs, check the queue and work with your library. Enable the connection in Settings.", "MCP settings showing an active service on this computer and its local connection address."] },
  { id: "engines", title: "Multiengine", image: engines,
    de: ["ACE-Step läuft auf macOS, Windows und Linux. Auf geeigneten Apple-Silicon-Macs stehen unter anderem YuE2, HeartMuLa und Stable Audio 3 zur Wahl. Installiere die Engine und das passende Modell für dein Projekt.", "Engine-Verwaltung mit ACE-Step, audio.cpp, YuE2 und PyTorch."],
    en: ["ACE-Step runs on macOS, Windows and Linux. Compatible Apple Silicon Macs can also use YuE2, HeartMuLa and Stable Audio 3, among others. Install the engine and model that fit your project.", "Engine settings listing ACE-Step, audio.cpp, YuE2 and PyTorch."] },
  { id: "offline", title: "100% Offline", image: offline,
    de: ["Sind Engines und Modelle eingerichtet, kannst du die Internetverbindung trennen. Musik erzeugen, Songs aus der lokalen Bibliothek anhören und Mischungen exportieren funktioniert auf deinem Rechner.", "Lokale Bibliothek mit dem geöffneten Wellenform-Player für Night Train."],
    en: ["Once your engines and models are installed, you can disconnect. Generate music, listen back from your local library and export mixes on your computer.", "Local library with the waveform player open for Night Train."] },
] as const;

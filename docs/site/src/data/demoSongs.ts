import allOnMyMachine from "../assets/songs/all-on-my-machine.m4a";
import allOnMyMachineHardtekk from "../assets/songs/all-on-my-machine-hardtekk.m4a";
import allesAufMeinemRechner from "../assets/songs/alles-auf-meinem-rechner.m4a";
import allesAufMeinemRechnerHardtekk from "../assets/songs/alles-auf-meinem-rechner-hardtekk.m4a";
import mundartCollab from "../assets/songs/mundart-collab.m4a";
import neonRain from "../assets/songs/neon-rain.m4a";
import neonWaves from "../assets/songs/neon-waves.m4a";
import neonregen from "../assets/songs/neonregen.m4a";
import swissPosse from "../assets/songs/swiss-posse.m4a";
import type { CityCharacter, CityPalette, CityScene } from "./city";
import type { Locale, LocalizedText } from "./releases";

/** The city changes to this look when the song starts. */
interface Look { scene: CityScene; palette: CityPalette; character: CityCharacter; }

export interface DemoSong {
  title: string;
  style: LocalizedText;
  source: string;
  seconds: number;
  /** Home pages that offer the song. */
  locales: readonly Locale[];
  look: Look;
}

/** Every song of the jukebox comes from this model. */
export const songModel = {
  name: "ACE Music v1 Flash", maker: "ACE Music", url: "https://acemusic.ai",
  note: {
    de: "erzeugt mit unserer experimentellen Engine Native MLX, gemastert in der App",
    en: "made with our experimental engine Native MLX, mastered in the app",
  },
} as const;

const styles = {
  boomBap: { de: "Boom Bap", en: "Boom bap" },
  electroPop: { de: "Elektropop", en: "Electro pop" },
  hardtekk: { de: "Hardtekk", en: "Hardtekk" },
  tripHop: { de: "Trip-Hop", en: "Trip-hop" },
} satisfies Record<string, LocalizedText>;

/** Songs that exist in German and in English share their look. */
const looks = {
  rain: { scene: "skyline", palette: "prism", character: "singer" },
  hardtekk: { scene: "soundwall", palette: "volt", character: "samurai" },
  machine: { scene: "sea", palette: "arctic", character: "netrunner" },
} satisfies Record<string, Look>;

/** The jukebox lists these songs in this order. Add an entry with its file in assets/songs and it appears. */
const demoSongs: readonly DemoSong[] = [
  { title: "Neonregen", style: styles.tripHop, source: neonregen, seconds: 224, locales: ["de"], look: looks.rain },
  { title: "Neon Rain", style: styles.tripHop, source: neonRain, seconds: 209, locales: ["en"], look: looks.rain },
  { title: "Immer für euch da (Swiss-Posse)", style: styles.boomBap, source: swissPosse, seconds: 264, locales: ["de", "en"],
    look: { scene: "market", palette: "ember", character: "dj" } },
  { title: "Alles auf meinem Rechner (Hardtekk)", style: styles.hardtekk, source: allesAufMeinemRechnerHardtekk, seconds: 134, locales: ["de"], look: looks.hardtekk },
  { title: "All on My Machine (Hardtekk)", style: styles.hardtekk, source: allOnMyMachineHardtekk, seconds: 134, locales: ["en"], look: looks.hardtekk },
  { title: "Alles auf meinem Rechner, alles bleibt hier", style: styles.electroPop, source: allesAufMeinemRechner, seconds: 153, locales: ["de"], look: looks.machine },
  { title: "All on My Machine", style: styles.electroPop, source: allOnMyMachine, seconds: 179, locales: ["en"], look: looks.machine },
  { title: "Immer für euch da (Mundart Collab)", style: styles.boomBap, source: mundartCollab, seconds: 259, locales: ["de"],
    look: { scene: "soundwall", palette: "ember", character: "bassist" } },
  { title: "Neon Waves (Instrumental)", style: styles.tripHop, source: neonWaves, seconds: 283, locales: ["de", "en"],
    look: { scene: "drive", palette: "prism", character: "bassist" } },
];

export const songsFor = (locale: Locale) => demoSongs.filter(song => song.locales.includes(locale));

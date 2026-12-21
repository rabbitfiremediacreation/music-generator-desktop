import type { CyberCharacter, CyberScene } from "../../../../frontend/cybertek/settings";
import type { LocalizedText } from "./releases";

export type CityScene = CyberScene;
export type CityCharacter = Exclude<CyberCharacter, "none">;

/** Scenes of the CyberTek theme that the hero offers, with their names in the app. */
export const cityScenes = [
  { id: "skyline", name: { de: "Skyline", en: "Skyline" } },
  { id: "market", name: { de: "Nachtmarkt", en: "Night market" } },
  { id: "soundwall", name: { de: "Boxenwand", en: "Speaker wall" } },
  { id: "drive", name: { de: "Nachtfahrt", en: "Night drive" } },
  { id: "sea", name: { de: "Klangmeer", en: "Sea of sound" } },
] as const satisfies readonly { id: CityScene; name: LocalizedText }[];

/** Palettes with four colors, as defined in frontend/react/cybertek/palettes.css. */
export const cityPalettes = [
  { id: "prism", name: "Prism", base: "#0c0b14", lights: ["#ff1f84", "#00cfff", "#ffc400", "#8f3dff"] },
  { id: "volt", name: "Volt", base: "#080c12", lights: ["#9dff1f", "#00cfff", "#ffc400", "#2f63ff"] },
  { id: "ember", name: "Ember", base: "#0e0a08", lights: ["#ff7a00", "#00b3a4", "#ff2a1f", "#ffc400"] },
  { id: "arctic", name: "Arctic", base: "#080c14", lights: ["#bfe8ff", "#1f63ff", "#14f5b0", "#7a4dff"] },
] as const;
export type CityPalette = typeof cityPalettes[number]["id"];

export const cityCopy = {
  de: {
    title: ["Schreib den Text.", "Dreh die Stadt auf."],
    pitch: "Music Generator macht aus deinen Worten Musik, auf deinem eigenen Rechner und ohne Abo.",
    invitation: "Drück auf Play: Die Stadt hört mit.",
    play: "Abspielen", pause: "Anhalten", seek: "Position im Song", songs: "Songs aus der App", scene: "Szene", colors: "Farben",
    windowAlt: "Das Studio im Theme CyberTek: links das Songformular mit ACE Music v1 Flash, rechts die Bibliothek mit Beispielsongs.",
    windowNote: "Entwicklungsstand von 0.5.0 mit Beispieldaten. Die Stadt dahinter zeichnet derselbe Code wie in der App.",
    power: "Stadt aufdrehen", powerOff: "Aus", powerHint: "Auf 0 steht die Stadt still.",
    tape: ["Kostenlos", "Open Source", "Ohne Abo", "Auf deinem Rechner"],
    by: "Modell von", error: "Der Song konnte nicht geladen werden. Versuche es noch einmal.",
  },
  en: {
    title: ["Write the words.", "Turn up the city."],
    pitch: "Music Generator turns your words into music, on your own computer and without a subscription.",
    invitation: "Press play: the city is listening.",
    play: "Play", pause: "Pause", seek: "Position in the song", songs: "Songs from the app", scene: "Scene", colors: "Colors",
    windowAlt: "The studio in the CyberTek theme: the song form with ACE Music v1 Flash on the left, the library with sample songs on the right.",
    windowNote: "0.5.0 development build with sample data. The city behind it is drawn by the same code as in the app.",
    power: "Turn up the city", powerOff: "Off", powerHint: "At 0 the city stands still.",
    tape: ["Free", "Open source", "No subscription", "On your computer"],
    by: "Model by", error: "The song could not be loaded. Please try again.",
  },
} as const;

import bass from "../assets/studio/bass.m4a";
import drums from "../assets/studio/drums.m4a";
import guitar from "../assets/studio/guitar.m4a";
import keys from "../assets/studio/keys.m4a";
import vocal from "../assets/studio/vocal.m4a";
import mixerDe from "../assets/studio/mixer-de.webp";
import mixerDeLit from "../assets/studio/mixer-de-lit.webp";
import mixerEn from "../assets/studio/mixer-en.webp";
import mixerEnLit from "../assets/studio/mixer-en-lit.webp";
import type { Locale, LocalizedText } from "./releases";

export const song = { title: "Immer für euch da", seconds: 54 };

/** The mixer at rest, and the same picture with its lamps and meters lit. */
export const mixerImages = {
  de: { rest: mixerDe, lit: mixerDeLit },
  en: { rest: mixerEn, lit: mixerEnLit },
} as const satisfies Record<Locale, object>;

export type TrackId = "vocal" | "drums" | "bass" | "guitar" | "keys";

/** Tracks in the order of the picture. The color lights the stage behind the window. */
export const tracks: readonly { id: TrackId; source: string; color: string; name: LocalizedText }[] = [
  { id: "vocal", source: vocal, color: "#df8ca2", name: { de: "Gesang", en: "Vocals" } },
  { id: "drums", source: drums, color: "#dfac64", name: { de: "Schlagzeug", en: "Drums" } },
  { id: "bass", source: bass, color: "#9d9dea", name: { de: "Bass", en: "Bass" } },
  { id: "guitar", source: guitar, color: "#8db28b", name: { de: "Gitarre", en: "Guitar" } },
  { id: "keys", source: keys, color: "#75b0c7", name: { de: "Keys", en: "Keys" } },
];

export const studioDemoCopy = {
  de: {
    title: ["Schreib deinen Text.", "Misch deinen Song."],
    pitch: "Music Generator macht aus deinen Worten Musik, auf deinem eigenen Rechner und ohne Abo. Probier den Mixer gleich hier aus: Drück auf Play und schalte einzelne Spuren stumm.",
    listen: "Reinhören", stop: "Anhalten", play: `${song.title} abspielen`, pause: `${song.title} anhalten`, seek: "Position im Song", mute: "stummschalten",
    error: "Der Song konnte nicht geladen werden. Versuche es noch einmal.",
    alt: "Der Mixer der App mit dem Song „Immer für euch da“: Wellenformen und Kanalzüge für Gesang, Schlagzeug, Bass, Gitarre und Keys und der Masterkanal.",
    caption: "„Immer für euch da“ entstand mit YuE2 aus ein paar Zeilen Text und dem Stil „Trip-Hop, Lo-Fi“. Das neue Trennmodell MVSep Mega 53 hat daraus fünf Spuren gemacht. Beides lief auf einem Mac mit M5 Pro.",
  },
  en: {
    title: ["Write your lyrics.", "Mix your song."],
    pitch: "Music Generator turns your words into music, on your own computer and without a subscription. Try the mixer right here: press play and mute individual tracks.",
    listen: "Listen", stop: "Pause", play: `Play ${song.title}`, pause: `Pause ${song.title}`, seek: "Position in the song", mute: "mute",
    error: "The song could not be loaded. Please try again.",
    alt: "The app’s mixer with the song “Immer für euch da”: waveforms and channel strips for vocals, drums, bass, guitar and keys, and the master channel.",
    caption: "“Immer für euch da” (“Always there for you”) was made with YuE2 from a few lines of German lyrics and the style “trip hop, lo-fi”. The new separation model MVSep Mega 53 split it into five tracks. Both ran on a Mac with an M5 Pro.",
  },
} as const;

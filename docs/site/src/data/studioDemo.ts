import bass from "../assets/studio/bass.m4a";
import drums from "../assets/studio/drums.m4a";
import other from "../assets/studio/other.m4a";
import mixerDe from "../assets/studio/mixer-de.webp";
import mixerDeLit from "../assets/studio/mixer-de-lit.webp";
import mixerEn from "../assets/studio/mixer-en.webp";
import mixerEnLit from "../assets/studio/mixer-en-lit.webp";
import type { Locale, LocalizedText } from "./releases";

export const song = { title: "Rooftop Season", seconds: 54 };

/** The mixer at rest, and the same picture with its lamps and meters lit. */
export const mixerImages = {
  de: { rest: mixerDe, lit: mixerDeLit },
  en: { rest: mixerEn, lit: mixerEnLit },
} as const satisfies Record<Locale, object>;

export type TrackId = "drums" | "bass" | "other";

/** Tracks with the colors the app gives them. */
export const tracks: readonly { id: TrackId; source: string; color: string; name: LocalizedText }[] = [
  { id: "drums", source: drums, color: "#e2b25c", name: { de: "Schlagzeug", en: "Drums" } },
  { id: "bass", source: bass, color: "#9d8bf0", name: { de: "Bass", en: "Bass" } },
  { id: "other", source: other, color: "#63bec7", name: { de: "Klavier", en: "Piano" } },
];

export const studioDemoCopy = {
  de: {
    title: ["Schreib einen Satz.", "Misch einen Song."],
    pitch: "Music Generator macht aus deinen Worten Musik, auf deinem eigenen Rechner. Probier den Mixer gleich hier aus: Drück auf Play und schalte einzelne Spuren stumm.",
    listen: "Reinhören", stop: "Anhalten", play: `${song.title} abspielen`, pause: `${song.title} anhalten`, seek: "Position im Song", mute: "stummschalten",
    error: "Der Song konnte nicht geladen werden. Versuche es noch einmal.",
    alt: "Der Mixer der App mit dem Song Rooftop Season: Wellenformen, drei Kanalzüge für Schlagzeug, Bass und Begleitung und der Masterkanal.",
    caption: "Rooftop Season entstand aus einem Satz: „Ein Sommerabend auf dem Dach. Besenschlagzeug, warmer Kontrabass und ein leises Klavier.“ Auf einem Mac mit M5 Pro war der Song in unter einer Minute fertig.",
  },
  en: {
    title: ["Write a sentence.", "Mix a song."],
    pitch: "Music Generator turns your words into music, on your own computer. Try the mixer right here: press play and mute individual tracks.",
    listen: "Listen", stop: "Pause", play: `Play ${song.title}`, pause: `Pause ${song.title}`, seek: "Position in the song", mute: "mute",
    error: "The song could not be loaded. Please try again.",
    alt: "The app’s mixer with the song Rooftop Season: waveforms, three channel strips for drums, bass and accompaniment, and the master channel.",
    caption: "Rooftop Season came from one sentence, written in German: “A summer evening on the roof. Brushed drums, warm double bass and a quiet piano.” On a Mac with an M5 Pro the song was ready in under a minute.",
  },
} as const;

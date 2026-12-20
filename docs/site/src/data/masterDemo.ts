import deMaster from "../assets/mastering/de-master.m4a";
import deOriginal from "../assets/mastering/de-original.m4a";
import enMaster from "../assets/mastering/en-master.m4a";
import enOriginal from "../assets/mastering/en-original.m4a";
import waves from "../assets/mastering/waves.json";

/** The same 24 seconds of one song before and after mastering, at equal loudness. `waves` holds their peaks in percent. */
export const masterDemo = {
  seconds: 24,
  de: {
    sources: { original: deOriginal, master: deMaster }, waves: waves.de,
    play: "Vergleich abspielen", pause: "Vergleich anhalten", version: "Hörfassung", error: "Der Vergleich konnte nicht geladen werden. Versuche es noch einmal.",
    caption: "Ausschnitt aus „Alles auf meinem Rechner“, gemastert in der App. Beide Fassungen sind hier gleich laut.",
  },
  en: {
    sources: { original: enOriginal, master: enMaster }, waves: waves.en,
    play: "Play the comparison", pause: "Pause the comparison", version: "Listening version", error: "The comparison could not be loaded. Please try again.",
    caption: "Excerpt from “Neon Rain”, mastered in the app. Both versions play equally loud here.",
  },
} as const;

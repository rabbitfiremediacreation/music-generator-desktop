import { BACKINGS, BASS_LINES, BASS_TONES, BRIDGES, CALM, CHORD_TONES, CONTOURS, DRIVING, DRUM_PARTS, DRUM_TONES, ENDINGS, FOCUSES, LAYER_TONES, LEAD_TONES, MOTIF_RETURNS, RHYTHMS,
  SOLO_PHRASINGS, SOLO_PLACEMENTS, SOLO_TIMBRES, SPACES, SURFACES, VOCAL_PHRASINGS, VOICES, VOICE_TIMBRES, VOICINGS } from "./arrangement";
import { PALETTES } from "./palettes";
import type { Palette } from "./palettes/palette";
import { oneOf, type Phrase } from "./phrase";

const words = (list: readonly string[]): Phrase => oneOf(...list);

const rhythmSection = ({ drums, basses }: Palette): Phrase => [
  words(DRUM_TONES), " ", words(drums), " ", words(DRUM_PARTS), ", ", words(BASS_TONES), " ", words(basses), " ", words(BASS_LINES), ". ",
];

const motif = ({ leads, chords }: Palette): Phrase => [
  words(LEAD_TONES), " ", words(leads), " introduces a ", words(CONTOURS), " ", words(RHYTHMS), " motif over ", words(CHORD_TONES), " ", words(chords), " ", words(VOICINGS), ". ",
];

const VOCALS: Phrase = [words(VOICE_TIMBRES), " ", words(VOICES), " sings ", words(VOCAL_PHRASINGS), ", with ", words(BACKINGS), ". "];

const answer = ({ soloists }: Palette): Phrase => [
  words(SOLO_TIMBRES), " ", words(soloists), " answers ", words(SOLO_PHRASINGS), ", ", words(SOLO_PLACEMENTS), ". ",
];

const development = ({ layers }: Palette, section: string): Phrase => [
  `The ${section} repeats the motif `, words(MOTIF_RETURNS), ", with ", words(LAYER_TONES), " ", words(layers), ". Bridge: ", words(BRIDGES), "; ending: ", words(ENDINGS), ". ",
];

const MIX: Phrase = [words(SURFACES), " ", words(SPACES), " mix with ", words(FOCUSES), "."];

/**
 * Open with a mood, then let the genre select the palette that the continuation uses.
 * Choosing the palette where the genre appears keeps every decision readable from the text.
 */
const prompt = (continuation: (palette: Palette) => Phrase): Phrase => oneOf(...[CALM, DRIVING].map(({ darker, brighter, grooves }) => [
  words(darker), " yet ", words(brighter), " ", oneOf(...PALETTES.map(palette => [
    words(palette.genres), " with a ", words(grooves), " groove. ", continuation(palette), MIX,
  ])),
]));

export const INSTRUMENTAL_PROMPT = prompt(palette => [
  rhythmSection(palette), motif(palette), answer(palette), development(palette, "climax"),
]);
export const VOCAL_PROMPT = prompt(palette => [
  rhythmSection(palette), motif(palette), VOCALS, development(palette, "chorus"),
]);

export interface PromptExample {
  name: string;
  prompt: string;
  /** Matching entries of STYLE_TAGS, so the suggestions below the style field appear selected. */
  style: string;
}

/** Complete starting points. They leave vocals open, so each one also works for instrumentals. */
export const PROMPT_EXAMPLES: readonly PromptExample[] = [
  {
    name: "Indie Rock",
    prompt: "Energetic indie rock with a driving groove. Jangly electric guitars trade a bright, catchy riff over melodic picked bass and tight live drums. "
      + "The verses stay lean; the chorus opens up with layered, overdriven guitars and tambourine. "
      + "A quiet bridge with only bass and drums builds into a big final chorus. Warm, slightly raw garage sound.",
    style: "rock, guitar, upbeat",
  },
  {
    name: "Lo-Fi",
    prompt: "Relaxed lo-fi hip hop with a slow, slightly swung beat. Dusty drums and soft vinyl crackle sit under warm Rhodes chords and a round upright bass. "
      + "A jazz guitar plays a short, nostalgic melody that returns with small variations. "
      + "The drums drop out for a few bars in the middle, then ease back in. Mellow, tape-saturated mix.",
    style: "lo-fi, hip hop, chillout",
  },
  {
    name: "Acoustic Folk",
    prompt: "Intimate acoustic folk with a gentle, steady pulse. A fingerpicked guitar carries a simple, hopeful melody over soft upright bass and brushed drums. "
      + "A fiddle answers the guitar between phrases; the chorus adds mandolin and light foot stomps. "
      + "The last verse strips back to solo guitar before a quiet ending. Natural room sound, close and warm.",
    style: "acoustic, guitar",
  },
];

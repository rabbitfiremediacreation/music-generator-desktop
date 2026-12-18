import TITLE from "../assets/random-titles.json";

const STYLE_GROUPS = {
  genre: ["trip hop", "downtempo", "dub", "deep house", "funky house", "techno", "drum and bass", "post-rock", "neo-soul", "dark ambient", "boom bap", "orchestral",
    "pop", "rock", "hip hop", "electronic", "lo-fi", "jazz", "ambient", "synthwave", "acoustic", "cinematic",
    "country", "80s pop", "eurotrash", "90s dance", "chillout"],
  vocals: ["female vocals", "male vocals"],
  instr: ["piano", "guitar", "groovy bassline", "disco strings"],
  mood: ["upbeat", "melancholic", "dreamy"],
};
const STYLE_TAGS = [...STYLE_GROUPS.genre, ...STYLE_GROUPS.vocals, ...STYLE_GROUPS.instr, ...STYLE_GROUPS.mood];

const pick = <T>(a: readonly T[]): T => a[Math.floor(Math.random() * a.length)];

// Ein Genre, dazu null bis zwei weitere Begriffe (zweites Genre, Instrument, Stimmung, bei Gesang auch Stimme):
// höchstens drei Begriffe, gern auch nur einer
const randomStyle = (instrumental: boolean) => {
  const genre = pick(STYLE_GROUPS.genre);
  let second;
  do second = pick(STYLE_GROUPS.genre); while (second === genre);
  const pool = [second, pick(STYLE_GROUPS.instr), pick(STYLE_GROUPS.mood)];
  if (!instrumental) pool.push(pick(STYLE_GROUPS.vocals));
  const extra = Math.floor(Math.random() * 3);   // 0, 1 oder 2
  const parts = [genre];
  for (let i = 0; i < extra; i++) parts.push(pool.splice(Math.floor(Math.random() * pool.length), 1)[0]);
  return parts.join(", ");
};
const randomTitle = () => `${pick(TITLE.adj)} ${pick(TITLE.noun)}`;

export { STYLE_TAGS, randomStyle, randomTitle };
export { randomPrompt } from "./random-prompt";

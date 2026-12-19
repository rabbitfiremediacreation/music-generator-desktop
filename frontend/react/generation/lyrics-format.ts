const songTags = ["[Intro]", "[Verse]", "[Pre-Chorus]", "[Chorus]", "[Bridge]", "[Outro]"];
const formats: Record<string, readonly string[]> = {
  "ace-step": songTags,
  acestep: songTags,
  heartmula: ["[Intro]", "[Verse]", "[Prechorus]", "[Chorus]", "[Bridge]", "[Outro]"],
  mulacover: ["[Intro]", "[Verse]", "[Chorus]", "[Interlude]", "[Bridge]", "[Outro]"],
  "minimax-music3": [...songTags.slice(0, 4), "[Post-Chorus]", "[Bridge]", "[Instrumental]", "[Solo]", "[Outro]"],
  yue2: [...songTags.slice(0, 4), "[Interlude]", ...songTags.slice(4)],
  "ace-music-flash": songTags,
  diffrhythm2: ["[intro]", "[verse]", "[chorus]", "[bridge]", "[hook]", "[break]", "[solo]", "[inst]", "[outro]"],
};

export function lyricsFormat(provider: string | undefined, de: boolean) {
  const tags = formats[provider ?? ""] ?? [];
  const placeholder = tags.length
    ? `${tags[1]}\n…\n\n${tags.find(tag => tag.toLowerCase() === "[chorus]")}\n…`
    : "";
  if (provider === "diffrhythm2") return {
    tags, placeholder,
    hint: de ? "Englisch oder Mandarin. Abschnittsmarken gehören auf eine eigene Zeile." : "Use English or Mandarin. Put each section tag on its own line.",
  };
  if (provider === "minimax-music3") return {
    tags, placeholder,
    hint: de ? "Abschnittsmarken auf eigene Zeilen setzen. [Instrumental] markiert eine Passage im Song." : "Put each section tag on its own line. [Instrumental] marks a passage in the song.",
  };
  return { tags, placeholder, hint: tags.length ? (de ? "Abschnittsmarken auf eigene Zeilen setzen." : "Put each section tag on its own line.") : "" };
}

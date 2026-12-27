const en = {
  sections: "Song sections",
  names: { chorus: "Chorus", intro: "Intro", verse: "Verse", "pre-chorus": "Pre-chorus", bridge: "Bridge", interlude: "Interlude", "post-chorus": "Post-chorus", outro: "Outro", silence: "Silence" } as Record<string, string>,
  jump: (name: string, time: string) => `${name}, at about ${time}`,
  loop: "Repeat section",
  approximate: "Positions approximate",
  approximate_hint: "The positions are calculated from bars and tempo of the score. They are usually off by less than half a second, in single cases by about one second.",
  retake: "Start at a section (approximate)",
};

const de: typeof en = {
  sections: "Songparts",
  names: { chorus: "Refrain", intro: "Intro", verse: "Strophe", "pre-chorus": "Pre-Chorus", bridge: "Bridge", interlude: "Zwischenspiel", "post-chorus": "Post-Chorus", outro: "Outro", silence: "Stille" },
  jump: (name, time) => `${name}, etwa bei ${time}`,
  loop: "Songpart wiederholen",
  approximate: "Positionen ungefähr",
  approximate_hint: "Die Positionen sind aus Takten und Tempo der Partitur berechnet. Meist weichen sie weniger als eine halbe Sekunde ab, in Einzelfällen etwa eine Sekunde.",
  retake: "An einem Songpart beginnen (ungefähr)",
};

export const sectionText = (language: string) => language === "de" ? de : en;

/** The translated name, or the name as the score spells it. */
export const sectionName = (name: string, text: typeof en) => Object.hasOwn(text.names, name) ? text.names[name] : name;

const en = {
  midi_menu: "MIDI · Score",
  midi_description: "Planned notes and chords",
  midi_export: "Export as MIDI",
  midi_hint: "The MIDI file contains the planned score: vocals, instrument melody and chords on separate tracks. It is not a transcription of the recording, which can differ from it.",
  problems: {
    header: (_line: string, detail: string) => `The header line ${detail} is missing from the score or has a value the app does not know.`,
    notation: (line: string, detail: string) => `Line ${line} of the score contains notation the app does not know: ${detail}`,
    bar: (line: string) => `Line ${line} of the score contains a bar whose length does not match the meter.`,
    tie: (line: string) => `A tie in line ${line} of the score does not lead to the same note.`,
    voices: (line: string) => `The voices of the score have different lengths before the section in line ${line}.`,
    chord: (line: string, detail: string) => `Line ${line} of the score contains a chord the app does not know: ${detail}`,
    empty: () => "The score contains no notes.",
    size: () => "The score is too large for the app to read.",
    arrangement: () => "The sections cannot take this order without changing their music, for example because a held note reaches into the next section. Try another order.",
    missing: () => "This song has no stored score.",
  },
};

const de: typeof en = {
  midi_menu: "MIDI · Partitur",
  midi_description: "Geplante Noten und Akkorde",
  midi_export: "Als MIDI exportieren",
  midi_hint: "Die MIDI-Datei enthält die geplante Partitur: Gesang, Instrumentalmelodie und Akkorde auf eigenen Spuren. Sie ist keine Mitschrift der Aufnahme, die davon abweichen kann.",
  problems: {
    header: (_line, detail) => `Die Kopfzeile ${detail} fehlt in der Partitur oder hat einen Wert, den die App nicht kennt.`,
    notation: (line, detail) => `Zeile ${line} der Partitur enthält eine Notation, die die App nicht kennt: ${detail}`,
    bar: line => `Zeile ${line} der Partitur enthält einen Takt, dessen Länge nicht zur Taktart passt.`,
    tie: line => `Ein Haltebogen in Zeile ${line} der Partitur führt nicht zur selben Note.`,
    voices: line => `Die Stimmen der Partitur sind vor dem Abschnitt in Zeile ${line} unterschiedlich lang.`,
    chord: (line, detail) => `Zeile ${line} der Partitur enthält einen Akkord, den die App nicht kennt: ${detail}`,
    empty: () => "Die Partitur enthält keine Noten.",
    size: () => "Die Partitur ist zu groß für die App.",
    arrangement: () => "In dieser Reihenfolge würde sich die Musik der Songparts ändern, zum Beispiel weil ein gehaltener Ton in den nächsten Songpart reicht. Versuche eine andere Reihenfolge.",
    missing: () => "Zu diesem Song ist keine Partitur gespeichert.",
  },
};

export const scoreText = (language: string) => language === "de" ? de : en;

/** Explain why the backend could not read a score. It reports `flash_score_<problem>:<line>:<detail>`. */
export function scoreProblem(error: unknown, language: string): string {
  const message = error instanceof Error ? error.message : String(error);
  const [, problem, line = "", detail = ""] = /^flash_score_([a-z]+)(?::(\d*):(.*))?$/.exec(message) ?? [];
  const { problems } = scoreText(language);
  return problem in problems ? problems[problem as keyof typeof problems](line, detail) : message;
}

import { extensionStart } from "./flash/extension";
import { FLASH_PROVIDER, flashResult } from "./flash/profile";
import { withCreativity } from "./flash/sampling";
import { previewVocalLora } from "./browser-preview-flash";
import type { MasterEffect } from "./mastering/effect/types";
import { defaultMasterOptions, type MasterOptions, type MasterTrackSettings, type MasterTreatment, type SongMaster } from "./mastering/types";
import type { FlashChordSheet, FlashContinuation, FlashLeadSheet } from "./flash/types";
import type { Song } from "./types";

const original = "demo-vocals";
const verse = "[Verse]\nAuf den Dächern liegt der Abend\nund die Fähre legt schon ab.";
const chorus = "[Chorus]\nLichter am Kai, wir bleiben noch hier.\nDer Hafen wird leise, die Nacht gehört dir.";
const structure = ["intro", "verse", "chorus", "outro"];
const extended = ["intro", "verse", "chorus", "chorus", "outro"];

/** The demo score uses four-bar phrases at 120 BPM. */
export function previewParts(id: string) {
  const names = id === "demo-extended" ? extended : structure;
  return names.map(name => ({ name, seconds: name === "intro" || name === "outro" ? 8 : 16 }));
}

export function previewSections(id: string) {
  let end = 0;
  return previewParts(id).map(({ name, seconds }) => {
    const start = end;
    end += seconds;
    return { name, start, end };
  });
}

/** The chords of `previewScore` as the app would read them. */
export function previewChordSheet(id: string): FlashChordSheet {
  const sections = previewParts(id).map(({ name, seconds }) => {
    const bars = seconds / 2, names = ["C", "Am", "F", "G"];
    return { name, bars, chords: Array.from({ length: bars }, (_, bar) => ({ name: names[bar % 4], bar })) };
  });
  return { key: "C", tempo: 120, metre: "4/4", sections };
}

const verseMelody = "E2G2A4|G4E4|F2A2G4|D4C4|", chorusMelody = "G2A2c4|B2G2E4|A2G2F4|E4D4|";

/** The vocal line of `previewScore` as the app would write it down. */
export function previewLeadSheet(id: string): FlashLeadSheet {
  if (id === "demo-instrumental") throw new Error("flash_lead_sheet_unavailable");
  const sections = previewParts(id).map(({ name, seconds }) => {
    const melody = seconds === 8 ? "z8|z8|z8|z8|" : name === "verse" ? verseMelody : chorusMelody;
    const line = melody.split("|").slice(0, 4).map((bar, index) => `"${["C", "Am", "F", "G"][index]}"${bar}|`).join("");
    return { name, lines: Array(seconds / 8).fill(line) };
  });
  return { key: "C", tempo: 120, metre: "4/4", clef: "treble", sections };
}

export function previewScore(id: string, order?: number[]) {
  const parts = previewParts(id), instrumental = id === "demo-instrumental";
  const voices = instrumental ? "V: Ins" : "V: Vocal\nV: Ins";
  const lines = ["X:1", "M:4/4", "L:1/8", "Q:1/4=120", voices, "K:C"];
  for (const index of order ?? parts.keys()) {
    const { name, seconds } = parts[index];
    lines.push(`% ${name}`);
    if (!instrumental) {
      const melody = name === "verse" ? verseMelody : chorusMelody;
      lines.push("V: Vocal", seconds === 8 ? "Z4|" : melody.repeat(2));
    }
    lines.push("V: Ins", '"C"C2E2G2E2|"Am"A,2C2E2C2|"F"F,2A,2C2A,2|"G"G,2B,2D2B,2|'.repeat(seconds / 8));
  }
  return lines.join("\n");
}

/** A finished master as the app would store it. */
export function previewMaster(options: MasterOptions, effect?: MasterEffect): SongMaster {
  return {
    id: "demo-master", options, effect: effect?.name, status: "done", error: null, finished_at: new Date().toISOString(),
    result: { options: { ...options, style: options.style ?? "electronic" }, way: options.tracks ? "tracks" : "stereo", loudness_before: -16, loudness_after: -14, effect: effect?.name },
  };
}

/** What the app would propose for the separated tracks of a demo master. */
export function previewTreatment(song: Song, separated = song.master?.result?.way === "tracks", preset: MasterOptions["preset"] = "balanced"): MasterTreatment | null {
  if (!separated) return null;
  const settings = (threshold: number, ratio: number, low: number, mid: number, high: number): MasterTrackSettings => ({
    compressor: { threshold, ratio, attack_ms: 20, release_ms: 200 },
    equalizer: { low: { frequency: 100, gain: low }, mid: { frequency: 400, gain: mid }, high: { frequency: 5000, gain: high } },
  });
  const punch = preset === "punchy", warmth = preset === "warm", clear = preset === "clear";
  return {
    vocals: settings(5, punch ? 2 : 1.5, 0, warmth ? 1 : -.5, clear ? 2 : 1),
    drums: settings(8, punch ? 2.2 : 1.3, punch ? 1.5 : .5, -1, clear ? 1 : 0),
    bass: settings(4, punch ? 1.5 : 1, warmth ? 1 : 0, 0, 0),
    other: settings(7, 1.2, 0, warmth ? 1 : 0, clear ? 1.5 : .5),
  };
}

function example(id: string, title: string, steps = [16]): Song {
  const instrumental = id === "demo-instrumental", draft = id === "demo-draft", official = id === "demo-official";
  const longer = id === "demo-extended", rendering = id === "demo-rendering";
  const vocals = id === original || longer;
  const duration = draft ? 18 : previewSections(id).at(-1)!.end;
  const lyrics = instrumental ? "[Instrumental]" : [verse, chorus, ...(longer ? [chorus] : [])].join("\n\n");
  const style = instrumental ? "Ambient piano, brushed drums, warm bass" : "Indie pop, soft vocals, electric piano";
  const synthesis = official ? "ace-music-flash-mlx-4bit" : "ace-music-flash-native-4bit";
  const score = draft ? null : previewScore(id);
  const file = `${id}-${steps.at(-1)}.wav`;
  return {
    id, title: `Demo · ${title}`, group_id: longer ? original : id, letter: longer ? "B" : "A",
    created_at: "2026-12-19T10:00:00Z", finished_at: "2026-12-19T10:00:39Z", status: "done", message: null,
    caption: style, lyrics, seed: 42, favorite: id === original, folder_id: null, file, path: `/preview/${file}`, audio_missing: false,
    engine: FLASH_PROVIDER,
    params: {
      model_selection: { provider: FLASH_PROVIDER, synthesis, language: "" }, style, instrumental,
      ...(vocals && { lora: { id: previewVocalLora.id, scale: 0.75 }, lora_adapter: previewVocalLora }),
      lyrics: instrumental ? undefined : lyrics, duration, seed: 42, inference_steps: steps.at(-1),
      flash: {
        ...(vocals && { sampling: withCreativity(undefined, 2), plan_caption: "Soft lead vocal over electric piano, a bright chorus with close harmonies." }),
        retake: longer ? { song_id: original, seconds: extensionStart(48), extend: true } : undefined,
        source_song_id: rendering ? original : undefined, score: rendering && score ? score : undefined,
      },
    },
    result_meta: {
      duration, duration_source: "wav", bpm: 120, keyscale: "C major", runtime: official ? "acemusic" : "flash-mlx",
      audio_format: { container: "wav", encoding: "pcm", sample_rate_hz: 48000, channels: 2, bits_per_sample: 16 },
      flash: { session_id: id, score, draft, plan: { duration } },
    },
    master_active: true, master: id === original ? previewMaster(defaultMasterOptions) : null,
    renditions: [
      ...steps.map(steps => ({ id: `${id}-${steps}`, steps, status: "done" as const })),
      ...(rendering ? [{ id: "demo-ultra", steps: 100, status: "running" as const }] : []),
    ],
  };
}

export const previewFlashSongs = [
  example(original, "Lichter am Kai", [8, 16, 24]),
  example("demo-extended", "Lichter am Kai (verlängert)"),
  example("demo-instrumental", "Glasmeer (Instrumental)", [8, 16, 24, 32, 100]),
  example("demo-draft", "Uferlicht (Entwurf)", [8]),
  example("demo-official", "Funkstille (offizielle Engine)"),
  example("demo-rendering", "Lichter am Kai (Remix)", [16, 32]),
];

export const previewContinuation = (song: Song): FlashContinuation =>
  ({ retake: true, extend: song.result_meta?.runtime === "flash-mlx" && !flashResult(song)?.draft });

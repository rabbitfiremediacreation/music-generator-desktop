import { previewAudio } from "./browser-preview-audio";
import { previewJobs } from "./browser-preview-training-jobs";
import { FLASH_PROVIDER } from "./flash/profile";
import { songDuration, songLabel } from "./song-result";
import type { Clip, Dataset, DatasetSummary, Issue, Recording, UsageRight } from "./training/types";
import type { LoraAdapter, Song } from "./types";

type Handler = (args: Record<string, unknown>) => unknown;
type Fixture = [name: string, seconds: number, right: UsageRight | null, caption: string, bpm: number, key: string];

const fixtures: Fixture[] = [
  ["Low Tide", 184, "own", "Slow ambient piece with felt piano, tape hiss and distant field recordings", 72, "D minor"],
  ["Paper Lanterns", 146, "own", "Warm lo-fi beat with muted guitar, upright bass and brushed drums", 84, "F major"],
  ["Third Platform", 203, "permission", "Driving synthwave with arpeggios, gated snare and a wide analogue lead", 112, "A minor"],
  ["Glass Garden", 95, null, "", 0, ""],
  ["Old Harbour Waltz", 128, "public_domain", "Accordion waltz with double bass and light percussion", 96, "G major"],
];

const id = () => crypto.randomUUID();
const newClip = (start: number, end: number, caption = ""): Clip => ({ id: id(), start, end, caption, lyrics: "", issues: [] });
const newRecording = (name: string, seconds: number): Recording => ({
  id: id(), name, seconds, usage_right: null, split: "train", language: "", bpm: 0, key: "", trains_only: null, clips: [newClip(0, seconds)], issues: [],
});

/** The same bars every time, louder in the middle like a song. */
const peaks = (seconds: number) => Array.from({ length: 160 }, (_, bar) =>
  (0.25 + 0.6 * Math.sin(Math.PI * bar / 160)) * (0.6 + 0.4 * Math.abs(Math.sin(bar * (1 + seconds % 7)))));

/** Stands in for the check of the backend. */
function checked(dataset: Dataset): Dataset {
  const when = (issue: Issue, applies: boolean) => applies ? [issue] : [];
  const recordings = dataset.recordings.map(recording => ({
    ...recording, issues: when("usage_right", !recording.usage_right),
    clips: recording.clips.map(clip => ({ ...clip, issues: [
      ...when("caption", !clip.caption.trim()), ...when("too_short", clip.end - clip.start < 1), ...when("too_long", clip.end - clip.start > 600),
    ] })),
  }));
  const issues = when("no_training_clip", !recordings.some(({ split }) => split === "train"));
  const ready = ![...issues, ...recordings.flatMap(({ issues, clips }) => [...issues, ...clips.flatMap(clip => clip.issues)])].length;
  return { ...dataset, recordings, issues, ready };
}

/** Datasets that only live in this preview. Their recordings are invented. */
export function previewTraining(getSong: (id: unknown) => Song, keepLora: (adapter: LoraAdapter) => LoraAdapter): Record<string, Handler> {
  const invented = () => fixtures.map(([name, seconds, usage_right, caption, bpm, key], index): Recording => ({
    ...newRecording(name, seconds), usage_right, bpm, key, split: index === 4 ? "held_out" : "train", clips: [newClip(0, seconds, caption)],
  }));
  const example = (id: string, name: string, trigger_word: string, recordings: Recording[]): Dataset =>
    ({ id, name, trigger_word, recordings, issues: [], ready: false });
  let datasets = [
    example("demo-dataset", "Night songs", "nightsong", invented()),
    example("demo-ready", "Harbour tapes", "harbourtape", invented().filter(({ usage_right }) => usage_right)),
  ];
  const dataset = (wanted: unknown) => {
    const found = datasets.find(item => item.id === wanted);
    if (!found) throw new Error("training_dataset_missing");
    return found;
  };
  const all = () => datasets.flatMap(item => item.recordings);
  const recording = (wanted: unknown) => all().find(item => item.id === wanted)!;
  const owner = (clip: unknown) => all().find(item => item.clips.some(({ id }) => id === clip))!;
  const clip = (wanted: unknown) => owner(wanted).clips.find(item => item.id === wanted)!;
  const replaceClip = (wanted: unknown, clips: Clip[]) => {
    const found = owner(wanted);
    found.clips = found.clips.flatMap(item => item.id === wanted ? clips : [item]);
  };
  return {
    ...previewJobs(wanted => checked(dataset(wanted)), keepLora),
    training_datasets: () => datasets.map((item): DatasetSummary => ({
      id: item.id, name: item.name, recordings: item.recordings.length, ready: checked(item).ready,
      seconds: item.recordings.reduce((sum, { seconds }) => sum + seconds, 0),
    })),
    training_dataset: args => checked(dataset(args.id)),
    training_create_dataset: args => {
      const created: Dataset = { id: id(), name: String(args.name).trim(), trigger_word: "", recordings: [], issues: [], ready: false };
      datasets = [created, ...datasets];
      return created.id;
    },
    training_update_dataset: args => { Object.assign(dataset(args.id), args.change); },
    training_delete_dataset: args => { datasets = datasets.filter(item => item.id !== args.id); },
    training_pick: args => (args.folder ? ["Morning Fog", "Copper Sky"] : ["New Recording"]).map(name => ({ id: name, name: `${name}.wav` })),
    training_import_file: args => { dataset(args.dataset).recordings.push(newRecording(String(args.file), 120)); },
    training_import_song: args => {
      const song = getSong(args.song), added = newRecording(songLabel(song), songDuration(song) ?? 60);
      added.clips[0].caption = song.caption;
      if (song.params.model_selection?.provider === FLASH_PROVIDER) added.trains_only = FLASH_PROVIDER;
      dataset(args.dataset).recordings.push(added);
    },
    training_update_recording: args => { Object.assign(recording(args.id), args.change); },
    training_remove_recording: args => {
      for (const item of datasets) item.recordings = item.recordings.filter(({ id }) => id !== args.id);
    },
    training_recording_audio: args => {
      const { seconds } = recording(args.id);
      return { path: URL.createObjectURL(new Blob([previewAudio(Math.ceil(seconds))], { type: "audio/wav" })), peaks: peaks(seconds) };
    },
    training_add_clip: args => { const found = recording(args.recording); found.clips.push(newClip(0, found.seconds)); },
    training_update_clip: args => { Object.assign(clip(args.id), args.change); },
    training_remove_clip: args => replaceClip(args.id, []),
    training_split_clip: args => {
      const { start, end, caption } = clip(args.id), length = Number(args.seconds), rest = (end - start) % length;
      const count = Math.max(1, Math.floor((end - start) / length) + (rest < 5 ? 0 : 1));
      replaceClip(args.id, Array.from({ length: count }, (_, index) =>
        newClip(start + index * length, index === count - 1 ? end : start + (index + 1) * length, caption)));
    },
  };
}

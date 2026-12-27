// @vitest-environment happy-dom
import { NewSongButton } from "./NewSongButton";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { useState } from "react";
import { I18nProvider } from "../i18n";
import { Header } from "../Header";
import { useReferenceAudio } from "../audio/useReferenceAudio";
import { I18N, LANGS, setLang } from "../../i18n.js";
import { aceHelp } from "./ace-help";
import { GenerationAdmissionProvider } from "./admission";
import { GenerationForm, type GenerationFormProps } from "./GenerationForm";
import * as sceneImages from "./scene-images";
import { flashSong } from "../../flash/test-support";
import { rerecording, scoreTransfer } from "../../rerecord/transfer";
import { flashVersion } from "../../flash/versions";
import type { Generation, GenerationPolicy, Song } from "../../types";
import { catalogWithNativeProfiles, catalogWithAudioCraft, catalogWithDiffRhythm2, catalogWithFlash, catalogWithHeartMuLa, catalogWithMagenta, catalogWithMiniMax, catalogWithMuLaCover, catalogWithStableAudio } from "../models/model-fixtures";

const ipc = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: ipc.invoke, convertFileSrc: (p: string) => p, Channel: class {} }));
const selection = { provider: "acestep", synthesis: "sft.gguf", language: "lm.gguf" };
const clipSelection = { provider: "mimetic-a0", synthesis: "mimetic-a0-model.fp16.safetensors", language: "" };
const preferences = { duration: 90, bpm: 0, inference_steps: 30, lm_temperature: 1.2, variants: 2 };
const policy: GenerationPolicy = { backend: "gpu", cpu_iteration_behavior: "ask", recommended_steps: 80, defaults: { ...preferences, inference_steps: 80 } };
const clipPolicy: GenerationPolicy = { ...policy, available: true, capabilities: {
  prompt: true, lyrics: false, lyrics_required: false, instrumental: true, bpm: true, advanced: false, analysis: false,
  min_duration: 0, max_duration: 16, max_variants: 1, bars: [1, 2, 4],
} };
let requests: Generation[];
let currentPolicy: GenerationPolicy;
beforeEach(() => {
  setLang("de"); requests = []; currentPolicy = policy;
  ipc.invoke.mockImplementation(async (command: string, args: { request?: Generation }) => {
    if (command === "get_generation_form_preferences") return preferences;
    if (command === "generation_policy") return currentPolicy;
    if (command === "queue") return { queued: requests.length, running: [], active: false, progress: null, library: { count: 0, bytes: 0 } };
    if (command === "generate") { requests.push(args.request!); return { ids: ["song-1"] }; }
    if (command === "save_generation_form_preferences") return;
    throw new Error(`Unexpected command: ${command}`);
  });
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); });
function FormWithAudioControls(props: GenerationFormProps) {
  const reference = useReferenceAudio(props.selection);
  const [analysis, setAnalysis] = useState(props.analysis);
  return <><Header selection={props.selection} reference={reference}
    onAnalysis={(values, microphone) => setAnalysis(current => ({ values, microphone, revision: (current?.revision ?? 0) + 1 }))} />
    <GenerationForm {...props} reference={reference} analysis={analysis} /></>;
}

function mount(props: Partial<GenerationFormProps> = {}, withAudioControls = false) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
  const Form = withAudioControls ? FormWithAudioControls : GenerationForm;
  const view = (next: Partial<GenerationFormProps>) => <QueryClientProvider client={client}><I18nProvider><GenerationAdmissionProvider settingsBlocked={next.settingsBlocked}>{!withAudioControls && <NewSongButton form="genForm" />}<Form selection={selection} settingsBlocked={false} {...next} /></GenerationAdmissionProvider></I18nProvider></QueryClientProvider>;
  const rendered = render(view(props));
  return { ...rendered, client, changeProps(next: Partial<GenerationFormProps>) { rendered.rerender(view({ ...props, ...next })); } };
}

it.each([
  ["de", "Erweitert", "Doppelklick oder Eingabetaste für die direkte Eingabe"],
  ["en", "Advanced", "Double-click or press Enter to type a value"],
])("explains the ACE-Step synthesis sliders in %s and keeps the input hint", async (language, advanced, editTip) => {
  setLang(language);
  mount({ selection: { provider: "ace-step", synthesis: "acestep-v15-turbo-Q8_0.gguf", language: "acestep-5Hz-lm-0.6B-Q8_0.gguf" } });
  const user = userEvent.setup();
  await user.click(screen.getByText(advanced));
  await user.selectOptions(screen.getByRole("combobox", { name: "Solver" }), "stork4");
  await user.selectOptions(document.querySelector<HTMLSelectElement>("[name=dcw_mode]")!, "double");
  const help = aceHelp(language === "de", 3);
  for (const [name, text] of Object.entries(help)) {
    const slider = document.querySelector<HTMLInputElement>(`input[name=${name}]`)!;
    expect(slider.title).toBe(`${text}\n${editTip}`);
    const button = screen.getByRole("button", { name: `ℹ ${slider.getAttribute("aria-label")}` });
    expect(document.getElementById(button.getAttribute("aria-describedby")!)).toHaveProperty("textContent", text);
    button.focus();
    expect(document.activeElement).toBe(button);
  }
  expect(help.shift).toMatch(language === "de" ? "Standard für dieses Modell: 3." : "Default for this model: 3.");
});

it("groups ACE-Step controls and submits separate LM, synthesis and output values", async () => {
  mount({ selection: { provider: "ace-step", synthesis: "acestep-v15-base-Q8_0.gguf", language: "acestep-5Hz-lm-0.6B-Q8_0.gguf" } });
  const user = userEvent.setup();
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: /GENERIEREN/ });
  await waitFor(() => expect(generate.disabled).toBe(false));
  await user.click(screen.getByText("Erweitert"));
  expect(screen.getByText("Synthese")).toBeTruthy();
  fireEvent.change(screen.getByRole("slider", { name: "Latent Rescale" }), { target: { value: "1.15" } });
  await user.click(screen.getByText("Sprachmodell und Audio-Codes"));
  await user.selectOptions(screen.getByRole("combobox", { name: "LM-Seed-Modus" }), "fixed");
  fireEvent.change(screen.getByRole("slider", { name: "LM-Seed" }), { target: { value: "73" } });
  await user.type(screen.getByRole("textbox", { name: "LM-Negativprompt" }), "distorted vocals");
  await user.click(screen.getByText("Ausgabe"));
  await user.selectOptions(screen.getByRole("combobox", { name: "Audioformat" }), "mp3");
  await user.selectOptions(screen.getByRole("combobox", { name: "MP3-Bitrate (kbit/s)" }), "192");
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests[0]?.ace).toMatchObject({
    latent_rescale: 1.15, lm_seed: 73, lm_negative_prompt: "distorted vocals", output_format: "mp3", mp3_bitrate: 192,
  }));
  fireEvent.change(screen.getByRole("slider", { name: "LM CFG" }), { target: { value: "1" } });
  expect(screen.queryByRole("textbox", { name: "LM-Negativprompt" })).toBeNull();
  fireEvent.change(screen.getByRole("slider", { name: "LM CFG" }), { target: { value: "2" } });
  expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: "LM-Negativprompt" }).value).toBe("distorted vocals");
  await user.click(screen.getByRole("switch", { name: "Sprachmodell überspringen" }));
  expect(screen.queryByRole("textbox", { name: "LM-Negativprompt" })).toBeNull();
});

it.each(["heartmula-oss-3b-hny-q8_0", "heartmula-oss-3b-f16"])("submits the flat advanced HeartMuLa settings for %s", async synthesis => {
  const profile = catalogWithHeartMuLa().profiles!.find(item => item.selection.synthesis === synthesis)!;
  currentPolicy = { ...policy, available: true, capabilities: profile.capabilities };
  mount({ selection: profile.selection });
  const user = userEvent.setup();
  fireEvent.change(await screen.findByRole("textbox", { name: "Stil-Tags" }), { target: { value: "folk,piano" } });
  fireEvent.change(screen.getByRole("textbox", { name: "Lyrics" }), { target: { value: "[Verse]\nThe paper kite" } });
  const advanced = screen.getByText("Erweitert");
  await user.click(advanced);
  expect(advanced.closest("details")?.querySelector("details")).toBeNull();
  fireEvent.change(screen.getByRole("slider", { name: "Temperatur" }), { target: { value: "0.8" } });
  fireEvent.change(screen.getByRole("slider", { name: "Codec-Schritte" }), { target: { value: "14" } });
  const split = screen.getByRole("switch", { name: "Text in Abschnitte teilen" });
  expect(screen.queryByRole("slider", { name: "Audio-Limit je Abschnitt (s)" })).toBeNull();
  await user.click(split);
  fireEvent.change(screen.getByRole("slider", { name: "Audio-Limit je Abschnitt (s)" }), { target: { value: "4.5" } });
  const memory = screen.getByRole<HTMLInputElement>("switch", { name: "Speicher sparen" });
  expect(memory.checked).toBe(true);
  await user.click(memory);
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "GENERIEREN" });
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests[0]?.heartmula).toMatchObject({
    temperature: 0.8, num_inference_steps: 14, infinite_mode: true,
    infinite_chunk_audio_duration_ms: 4500, mem_saver: false,
  }));
  await user.click(split);
  await waitFor(() => expect(generate.disabled).toBe(false));
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests[1]?.heartmula).toEqual({
    temperature: 0.8, num_inference_steps: 14, infinite_mode: false, mem_saver: false,
  }));
});

it("keeps conservative initial defaults and supported limits before backend values arrive",()=>{
  ipc.invoke.mockImplementation(()=>new Promise(()=>{}));
  const {container}=mount();
  const input=(name:string)=>container.querySelector<HTMLInputElement>(`[name="${name}"]`)!;
  expect(input("inference_steps").value).toBe("30");
  expect(input("lm_temperature").value).toBe("0.85");
  expect(input("duration").max).toBe("600");
  expect(input("inference_steps").max).toBe("200");
  expect(screen.queryByText(I18N.de.len_long)).toBeNull();
});
it.each(["Grundton", "Harmonie"])("submits one ACE-Step key when %s is selected first", async first => {
  mount();
  const user = userEvent.setup();
  await waitFor(() => expect(screen.getByRole<HTMLButtonElement>("button", { name: /GENERIEREN/ }).disabled).toBe(false));
  await user.click(screen.getByText("Erweitert"));
  const note = screen.getByRole<HTMLSelectElement>("combobox", { name: "Grundton" });
  const harmony = screen.getByRole<HTMLSelectElement>("combobox", { name: "Harmonie" });
  expect([...note.options].map(option => option.text)).toContain("C# / Db");
  expect(note.options).toHaveLength(13);
  expect([...harmony.options].map(option => option.text)).toEqual(["Auto", "Dur", "Moll"]);
  if (first === "Harmonie") {
    await user.selectOptions(harmony, "minor");
    expect(harmony.value).toBe("minor");
    expect(note.required).toBe(true);
    await user.selectOptions(note, "F#");
  } else {
    await user.selectOptions(note, "F#");
    expect(harmony.required).toBe(true);
    await user.selectOptions(harmony, "minor");
  }
  fireEvent.submit(note.form!);
  await waitFor(() => expect(requests[0]?.keyscale).toBe("F# minor"));
});
it("enters iterations inline on double-click and submits only the confirmed value", async () => {
  mount();
  const user = userEvent.setup();
  const generate = await screen.findByRole<HTMLButtonElement>("button", { name: /GENERIEREN/ });
  await waitFor(() => expect(generate.disabled).toBe(false));
  await user.click(screen.getByText("Erweitert"));
  const exactLabel = { name: "Iterationen (genauer Wert)" };
  expect(screen.queryByRole("spinbutton", exactLabel)).toBeNull();
  await user.dblClick(screen.getByRole("slider", { name: "Iterationen" }));
  const input = screen.getByRole<HTMLInputElement>("spinbutton", exactLabel);
  expect(document.activeElement).toBe(input);
  expect(input.value).toBe("30");
  fireEvent.change(input, { target: { value: "77" } });
  await user.keyboard("{Enter}");
  expect(requests).toHaveLength(0);
  expect(screen.queryByRole("spinbutton", exactLabel)).toBeNull();
  expect(screen.getByRole<HTMLInputElement>("slider", { name: "Iterationen" }).value).toBe("77");
  fireEvent.submit(generate.closest("form")!);
  await waitFor(() => expect(requests[0]?.inference_steps).toBe(77));
});
it("generates the displayed automatic prompt with saved numeric preferences and preserves it during editing", async () => {
  mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.submit(screen.getByRole("button", { name: "2× GENERIEREN" }).closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  const prompt = (screen.getByLabelText("Prompt") as HTMLTextAreaElement).value;
  expect(prompt.trim().length).toBeGreaterThan(0);
  expect(requests[0]).toMatchObject({ prompt, duration: 90, variants: 2, inference_steps: 30, instrumental: true, lyrics: "", model_selection: selection });
  expect(screen.getByText("GENERATED")).toBeTruthy();
  fireEvent.change(screen.getByLabelText("Prompt"), { target: { value: "A quiet lake" } });
  expect(screen.queryByText("GENERATED")).toBeNull();
});
it("adds, combines and removes the new house and disco style suggestions", async () => {
  mount();
  const user = userEvent.setup();
  const style = await screen.findByRole<HTMLTextAreaElement>("textbox", { name: "Stil" });
  await user.click(screen.getByText("Stilvorschläge"));
  const tags = ["funky house", "groovy bassline", "disco strings"];
  for (const name of tags) {
    await user.click(screen.getByRole("button", { name, pressed: false }));
  }
  expect(style.value).toBe("funky house, groovy bassline, disco strings");
  for (const name of tags) {
    await user.click(screen.getByRole("button", { name, pressed: true }));
  }
  expect(style.value).toBe("");
});
it("allows fifteen minutes only when the length override is enabled", async () => {
  mount();
  const length = screen.getByRole<HTMLInputElement>("slider", { name: "Länge" });
  const choice = screen.getByRole("switch", { name: "Empfohlene Maximallänge ignorieren" });
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "2× GENERIEREN" });
  await waitFor(() => expect(generate.disabled).toBe(false));
  expect(length.max).toBe("600");
  fireEvent.click(choice);
  expect(length.max).toBe("900");
  fireEvent.change(length, { target: { value: "900" } });
  fireEvent.submit(generate.closest("form")!);
  await waitFor(() => expect(requests[0]).toMatchObject({ duration: 900, ignore_recommended_duration: true }));
  fireEvent.click(choice);
  expect(length.max).toBe("600");
  expect(length.value).toBe("90");
});
it("submits DiffRhythm lyrics and style text with the selected duration and seed", async () => {
  const diffrhythm = catalogWithDiffRhythm2().profiles![0];
  currentPolicy = { ...policy, backend: "unknown", available: true, capabilities: diffrhythm.capabilities };
  mount({ selection: diffrhythm.selection });
  const style = await screen.findByRole("textbox", { name: "Stilbeschreibung" });
  expect(screen.getByRole("textbox", { name: "Stilbeschreibung", description: "Beschreibe, wie der Song klingen soll." })).toBe(style);
  const lyrics = screen.getByRole("textbox", { name: "Lyrics" });
  const prompt = screen.getByRole("textbox", { name: "Prompt" });
  expect(screen.queryByRole("slider", { name: "BPM" })).toBeNull();
  const steps = screen.getByRole<HTMLInputElement>("slider", { name: "Iterationen" });
  const cfg = screen.getByRole<HTMLInputElement>("slider", { name: "Guidance (CFG)" });
  expect([steps.value, cfg.value]).toEqual(["16", "2"]);
  fireEvent.change(steps, { target: { value: "32" } });
  fireEvent.change(cfg, { target: { value: "3.5" } });
  const generate = screen.getByRole("button", { name: "GENERIEREN" }) as HTMLButtonElement;
  expect(generate.disabled).toBe(true);
  fireEvent.change(style, { target: { value: "Soft piano under an intimate folk vocal" } });
  fireEvent.change(prompt, { target: { value: "Build from a whisper" } });
  fireEvent.change(lyrics, { target: { value: "一场雨落下\nThe rain is falling" } });
  const duration = screen.getByRole("slider", { name: "Länge" }) as HTMLInputElement;
  expect(Number(duration.min)).toBe(diffrhythm.capabilities.min_duration);
  expect(Number(duration.max)).toBe(diffrhythm.capabilities.max_duration);
  fireEvent.change(duration, { target: { value: duration.min } });
  fireEvent.change(screen.getByRole("spinbutton", { name: "Seed" }), { target: { value: "123" } });
  fireEvent.submit(generate.closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toEqual({
    model_selection: diffrhythm.selection, folder_id: null, title: "", prompt: "Build from a whisper", style: "Soft piano under an intimate folk vocal",
    lyrics: "一场雨落下\nThe rain is falling", duration: Number(duration.min), seed: 123,
    variants: 1, instrumental: false, keep_caption: true, inference_steps: 32, cfg_scale: 3.5,
  });
  expect(ipc.invoke.mock.calls.some(([command]) => command === "save_generation_form_preferences")).toBe(false);
  expect(screen.queryByRole("dialog")).toBeNull();
});
it("computes a clip from 4/4 bars and BPM and blocks submissions over 16 seconds", async () => {
  currentPolicy = clipPolicy;
  const { container } = mount({ selection: clipSelection });
  const description = await screen.findByRole("textbox", { name: "Beschreibung" });
  expect(screen.getByRole("textbox", { name: "Beschreibung", description: "Prompt und Stil-Tags werden als eine Beschreibung ans Modell gesendet." })).toBe(description);
  const generate = screen.getByRole("button", { name: "GENERIEREN" }) as HTMLButtonElement;
  expect(generate.disabled).toBe(true);
  expect(screen.queryByRole("slider", { name: "Länge" })).toBeNull();
  const style = screen.getByRole("textbox", { name: "Stil" });
  fireEvent.change(style, { target: { value: "funk" } });
  await waitFor(() => expect(generate.disabled).toBe(false));
  expect(screen.queryByRole("textbox", { name: "Lyrics" })).toBeNull();
  const bars = screen.getByRole<HTMLSelectElement>("combobox", { name: "Takte (4/4)" });
  expect([...bars.options].map(option => option.value)).toEqual(["1", "2", "4"]);
  const bpm = screen.getByRole("slider", { name: "BPM" });
  expect(screen.getByText("Länge: 2 s")).toBeTruthy();
  fireEvent.change(description, { target: { value: "boom bap drum loop" } });
  fireEvent.change(bars, { target: { value: "4" } });
  fireEvent.change(bpm, { target: { value: "59" } });
  expect(screen.getByText(/maximal 16 Sekunden/)).toBeTruthy();
  expect(generate.disabled).toBe(true);
  fireEvent.submit(container.querySelector("form")!);
  expect(requests).toHaveLength(0);
  fireEvent.change(bpm, { target: { value: "60.5" } });
  expect(generate.disabled).toBe(true);
  fireEvent.change(bpm, { target: { value: "60" } });
  expect(screen.getByText("Länge: 16 s")).toBeTruthy();
  expect(generate.disabled).toBe(false);
  fireEvent.change(screen.getByRole("spinbutton", { name: "Seed" }), { target: { value: "123" } });
  fireEvent.submit(container.querySelector("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toEqual({
    model_selection: clipSelection, title: "", folder_id: null, instrumental: true, lyrics: "",
    prompt: "boom bap drum loop", style: "funk", bars: 4, bpm: 60, duration: 16, variants: 1, seed: 123, keep_caption: true,
  });
  expect(ipc.invoke.mock.calls.some(([command]) => command === "save_generation_form_preferences")).toBe(false);
});
it("restores the saved clip meter and seed from a library item", async () => {
  currentPolicy = clipPolicy;
  const song = { id: "clip", title: "Bass loop", seed: 123, params: {
    model_selection: clipSelection, prompt: "finger bass in A minor", bars: 2, bpm: 95, duration: 480 / 95,
  } } as Song;
  mount({ selection: clipSelection, reuse: { song, revision: 1 } });
  const description = await screen.findByRole<HTMLTextAreaElement>("textbox", { name: "Beschreibung" });
  await waitFor(() => expect(description.value).toBe("finger bass in A minor"));
  expect(screen.getByRole<HTMLSelectElement>("combobox", { name: "Takte (4/4)" }).value).toBe("2");
  expect(screen.getByRole<HTMLInputElement>("slider", { name: "BPM" }).value).toBe("95");
  expect(screen.getByRole<HTMLInputElement>("spinbutton", { name: "Seed" }).value).toBe("123");
  expect(screen.getByText("Länge: 5,053 s")).toBeTruthy();
});
it("submits restored non-default Mimetic steps and CFG and resets to the model default", async () => {
  const inference = { steps: { min: 1, max: 200, default: 50 }, cfg_scale: { min: 1, max: 15, default: 6, step: 0.5 } };
  currentPolicy = { ...clipPolicy, recommended_steps: 50, defaults: { ...preferences, inference_steps: 50 }, capabilities: { ...clipPolicy.capabilities!, inference } };
  const song = { id: "clip", title: "House", seed: 17, params: {
    model_selection: clipSelection, prompt: "house drums", bars: 2, bpm: 100, duration: 4.8,
    inference_steps: 32, cfg_scale: 4.5, mimetic: { negative_prompt: "open hi-hats" },
  } } as Song;
  mount({ selection: clipSelection, reuse: { song, revision: 1 } });
  const description = await screen.findByRole<HTMLTextAreaElement>("textbox", { name: "Beschreibung" });
  await waitFor(() => expect(description.value).toBe("house drums"));
  await waitFor(() => {
    expect(screen.getByRole<HTMLInputElement>("slider", { name: "Iterationen" }).value).toBe("32");
    expect(screen.getByRole<HTMLInputElement>("slider", { name: "Guidance (CFG)" }).value).toBe("4.5");
  });
  const steps = screen.getByRole<HTMLInputElement>("slider", { name: "Iterationen" });
  const cfg = screen.getByRole<HTMLInputElement>("slider", { name: "Guidance (CFG)" });
  expect(steps.max).toBe("200");
  expect(cfg.max).toBe("15");
  expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Negativprompt" }).value).toBe("open hi-hats");
  fireEvent.submit(screen.getByRole("button", { name: "GENERIEREN" }).closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({
    model_selection: clipSelection, prompt: "house drums", bars: 2, bpm: 100, duration: 4.8,
    inference_steps: 32, cfg_scale: 4.5, seed: 17, variants: 1, mimetic: { negative_prompt: "open hi-hats" },
  });
  fireEvent.change(cfg, { target: { value: "1" } });
  expect(screen.queryByRole("textbox", { name: "Negativprompt" })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Neuer Song…" }));
  await waitFor(() => {
    expect(screen.getByRole<HTMLInputElement>("slider", { name: "Iterationen" }).value).toBe("50");
    expect(screen.getByRole<HTMLInputElement>("slider", { name: "Guidance (CFG)" }).value).toBe("6");
  });
});

it.each(catalogWithStableAudio().profiles!.map(profile => profile.selection))("uses negative synthesis conditioning for $synthesis only when CFG is active", async model => {
  const profile = catalogWithStableAudio().profiles!.find(item => item.selection.synthesis === model.synthesis)!;
  currentPolicy = { ...policy, capabilities: profile.capabilities, available: true };
  mount({ selection: profile.selection });
  fireEvent.change(await screen.findByRole("textbox", { name: "Prompt" }), { target: { value: "slow guitar" } });
  fireEvent.click(screen.getByText("Erweitert"));
  expect(screen.queryByRole("textbox", { name: "Negativprompt" })).toBeNull();
  fireEvent.change(screen.getByRole("slider", { name: "Guidance (CFG)" }), { target: { value: "2" } });
  fireEvent.change(screen.getByRole("textbox", { name: "Negativprompt" }), { target: { value: "  distortion  " } });
  fireEvent.submit(screen.getByRole("button", { name: /GENERIEREN/ }).closest("form")!);
  await waitFor(() => expect(requests[0]).toMatchObject({
    prompt: "slow guitar", cfg_scale: 2, stable_audio: { negative_prompt: "distortion" },
  }));
});
it("loads an old Mimetic job without saved inference fields at the catalog defaults", async () => {
  currentPolicy = { ...clipPolicy, recommended_steps: 50, defaults: { ...preferences, inference_steps: 50 }, capabilities: { ...clipPolicy.capabilities!, inference: {
    steps: { min: 1, max: 200, default: 50 }, cfg_scale: { min: 1, max: 15, default: 6, step: 0.5 },
  } } };
  const song = { id: "legacy", title: "Old clip", seed: 42, params: {
    model_selection: clipSelection, prompt: "one bar drums", bars: 1, bpm: 120, duration: 2,
  } } as Song;
  mount({ selection: clipSelection, reuse: { song, revision: 1 } });
  await screen.findByRole("textbox", { name: "Beschreibung" });
  await waitFor(() => {
    expect(screen.getByRole<HTMLInputElement>("slider", { name: "Iterationen" }).value).toBe("50");
    expect(screen.getByRole<HTMLInputElement>("slider", { name: "Guidance (CFG)" }).value).toBe("6");
  });
});

it("submits MAGNeT sampling and decoding groups at the checkpoint's fixed duration", async () => {
  const profile = catalogWithAudioCraft(true).profiles!.find(item => item.selection.synthesis === "magnet-small-30secs")!;
  currentPolicy = { ...policy, backend: "unknown", available: true, capabilities: profile.capabilities };
  mount({ selection: profile.selection });
  await screen.findByText("30 Sekunden");
  expect(screen.queryByRole("slider", { name: "Länge" })).toBeNull();
  expect(screen.queryByRole("textbox", { name: "Lyrics" })).toBeNull();
  fireEvent.change(screen.getByRole("textbox", { name: "Prompt" }), { target: { value: "instrumental funk" } });
  const user = userEvent.setup();
  const advanced = screen.getByText("Erweitert");
  await user.click(advanced);
  const modelFields = within(advanced.closest("details")!);
  const sampling = modelFields.getByText("Sampling", { selector: "summary" }).closest("details")!;
  fireEvent.change(within(sampling).getByRole("slider", { name: "Temperatur" }), { target: { value: "2" } });
  const decodingSummary = modelFields.getByText("Dekodierstufen");
  const decoding = decodingSummary.closest("details")!;
  expect(decoding.open).toBe(false);
  await user.click(decodingSummary);
  fireEvent.change(within(decoding).getByRole("slider", { name: "Stufe 1" }), { target: { value: "60" } });
  await user.selectOptions(within(decoding).getByRole("combobox", { name: "Span-Anordnung" }), "stride1");
  fireEvent.submit(screen.getByRole("button", { name: "GENERIEREN" }).closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ model_selection: profile.selection, prompt: "instrumental funk",
    duration: 30, variants: 1, lyrics: "", instrumental: false,
    magnet: { temperature: 2, decoding_steps: [60, 10, 10, 10], span_arrangement: "stride1" },
  });
  expect(requests[0].inference_steps).toBeUndefined();
});

it("queues a timed instrumental Magenta recording with a text prompt", async () => {
  const magenta = catalogWithMagenta(true).profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: magenta.capabilities };
  mount({ selection: magenta.selection });
  const duration = await screen.findByRole("slider", { name: "Aufnahmedauer" }) as HTMLInputElement;
  await waitFor(() => expect(duration.max).toBe("120"));
  expect(duration.min).toBe("10");
  expect(screen.queryByRole("textbox", { name: "Lyrics" })).toBeNull();
  expect(screen.queryByRole("slider", { name: "BPM" })).toBeNull();
  expect(screen.queryByRole("slider", { name: "Iterationen" })).toBeNull();
  fireEvent.change(screen.getByRole("textbox", { name: "Prompt" }), { target: { value: "Sparse jazz piano, soft brushing" } });
  fireEvent.change(duration, { target: { value: "18" } });
  fireEvent.change(screen.getByRole("slider", { name: "Stil-Guidance (CFG)" }), { target: { value: "1.5" } });
  const generate = screen.getByRole("button", { name: "GENERIEREN" });
  fireEvent.submit(generate.closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ model_selection: magenta.selection, prompt: "Sparse jazz piano, soft brushing", duration: 18, instrumental: true, lyrics: "", variants: 1, magenta: { cfg_musiccoca: 1.5 } });
});

it.each([120, 380])("submits a Stable Audio prompt and a duration limited to %s seconds", async max => {
  const profile = catalogWithStableAudio().profiles!.find(item => item.capabilities.max_duration === max)!;
  currentPolicy = { ...policy, backend: "unknown", available: true, capabilities: profile.capabilities };
  mount({ selection: profile.selection });
  const generate = await screen.findByRole("button", { name: "GENERIEREN" }) as HTMLButtonElement;
  await waitFor(() => expect(generate.disabled).toBe(false));
  expect(screen.queryByRole("textbox", { name: "Lyrics" })).toBeNull();
  expect(screen.queryByRole("slider", { name: "BPM" })).toBeNull();
  const duration = screen.getByRole("slider", { name: "Länge" }) as HTMLInputElement;
  expect(duration.max).toBe(String(max));
  fireEvent.change(duration, { target: { value: String(max) } });
  fireEvent.change(screen.getByRole("textbox", { name: "Prompt" }), { target: { value: "Slow jazz piano" } });
  fireEvent.submit(generate.closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({
    model_selection: profile.selection, duration: max, prompt: "Slow jazz piano",
    instrumental: true, lyrics: "", variants: 1,
  });
});
it("creates a described sound of 1 to 60 seconds and says when it is cut", async () => {
  const profile = catalogWithStableAudio().profiles!.find(item => item.selection.synthesis.includes("small-sfx"))!;
  currentPolicy = { ...policy, available: true, capabilities: { ...profile.capabilities, min_duration: 1, max_duration: 60, sound_effects: true } };
  mount({ selection: profile.selection });
  const user = userEvent.setup();
  await user.click(await screen.findByRole("button", { name: "Beispiele" }));
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "GENERIEREN" });
  expect(generate.disabled).toBe(true);
  expect(screen.queryByRole("button", { name: "Zufälligen Prompt würfeln" })).toBeNull();
  expect(screen.queryByRole("textbox", { name: "Style" })).toBeNull();
  expect(screen.queryByRole("switch", { name: I18N.de.ignore_recommended_duration })).toBeNull();
  expect(screen.getByText(/^Beschreibe das Geräusch auf Englisch/)).toBeTruthy();
  await user.click(screen.getByRole("menuitem", { name: "Schritte" }));
  const duration = screen.getByRole("slider", { name: "Länge" }) as HTMLInputElement;
  expect([duration.min, duration.max, duration.value]).toEqual(["1", "60", "8"]);
  expect(screen.queryByText(/^Unter 5 Sekunden/)).toBeNull();
  fireEvent.change(duration, { target: { value: "2" } });
  expect(screen.getByText(/^Unter 5 Sekunden/)).toBeTruthy();
  await waitFor(() => expect(generate.disabled).toBe(false));
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ model_selection: profile.selection, duration: 2, prompt: expect.stringMatching(/^Footsteps on gravel/), style: "", instrumental: true });
});
it("offers multiple Stable Audio versions with a random seed and one with a fixed seed", async () => {
  const profile = catalogWithStableAudio().profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: profile.capabilities };
  mount({ selection: profile.selection });
  const versions = await screen.findByRole<HTMLInputElement>("slider", { name: "Versionen" });
  expect(versions.max).toBe("10");
  expect(versions.value).toBe("1");
  fireEvent.change(versions, { target: { value: "3" } });
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "3× GENERIEREN" });
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests[0]).toMatchObject({ variants: 3, seed: -1 }));
  const seed = screen.getByRole("spinbutton", { name: "Seed" });
  fireEvent.change(seed, { target: { value: "42" } });
  expect(screen.queryByRole("slider", { name: "Versionen" })).toBeNull();
  const single = screen.getByRole<HTMLButtonElement>("button", { name: "GENERIEREN" });
  await waitFor(() => expect(single.disabled).toBe(false));
  fireEvent.submit(single.form!);
  await waitFor(() => expect(requests[1]).toMatchObject({ variants: 1, seed: 42 }));
  fireEvent.change(seed, { target: { value: "-1" } });
  expect(screen.getByRole<HTMLInputElement>("slider", { name: "Versionen" }).value).toBe("3");
});
it("passes MiniMax description, lyrics, output format and memory options through", async () => {
  const minimax = catalogWithMiniMax().profiles![0];
  currentPolicy = { ...policy, backend: "unknown", available: true, capabilities: minimax.capabilities };
  mount({ selection: minimax.selection });
  const description = await screen.findByRole("textbox", { name: "Strukturierte Beschreibung" });
  expect(screen.getByText("MiniMax-Music3")).toBeTruthy();
  const prompt = "Global Metadata: folk\nVocal Details: warm\nArrangement: strings";
  const lyrics = "[Verse]\nWe follow starlight";
  fireEvent.change(description, { target: { value: prompt } });
  fireEvent.change(screen.getByRole("textbox", { name: "Lyrics" }), { target: { value: lyrics } });
  const duration = screen.getByRole("slider", { name: "Länge" });
  expect(duration.getAttribute("title")).toContain("Generierungsbudget");
  fireEvent.change(duration, { target: { value: "180" } });
  fireEvent.change(screen.getByRole("spinbutton", { name: "Seed" }), { target: { value: "314159" } });
  const user = userEvent.setup();
  await user.click(screen.getByText("Erweitert"));
  const format = screen.getByRole<HTMLSelectElement>("combobox", { name: "Audioformat" });
  const memory = screen.getByRole<HTMLInputElement>("switch", { name: "Speicher sparen" });
  expect(format.value).toBe("wav16");
  expect(memory.checked).toBe(true);
  await user.selectOptions(format, "wav32");
  await user.click(memory);
  const generate = screen.getByRole("button", { name: "GENERIEREN" }) as HTMLButtonElement;
  expect(generate.disabled).toBe(false);
  fireEvent.submit(generate.closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({
    prompt, lyrics, duration: 180, seed: 314159, variants: 1, instrumental: false, model_selection: minimax.selection,
    minimax: { output_format: "wav32", mem_saver: false },
  });
  expect(requests[0].inference_steps).toBeUndefined();
});

it("offers only the supported section tags for vocal-only DiffRhythm 2", async () => {
  const profile = catalogWithDiffRhythm2().profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: profile.capabilities };
  mount({ selection: profile.selection });
  const lyrics = await screen.findByRole<HTMLTextAreaElement>("textbox", { name: "Lyrics" });
  expect(screen.queryByRole("combobox", { name: "Lyrics-Modus" })).toBeNull();
  expect(screen.queryByRole("combobox", { name: I18N.de.language_aria })).toBeNull();
  expect(screen.queryByRole("button", { name: "[Instrumental]" })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "[inst]" }));
  expect(lyrics.value).toBe("[inst]\n");
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "GENERIEREN" }).disabled).toBe(true);
});

it.each([
  [catalogWithHeartMuLa, "Stil-Tags", "style", "[Prechorus]", "[Pre-Chorus]"],
  [catalogWithMiniMax, "Strukturierte Beschreibung", "prompt", "[Instrumental]", "[Interlude]"],
])("offers an explicit experiment, keeps the draft and sends empty lyrics with the instrumental flag", async (catalog, input, field, supported, unsupported) => {
  const profile = catalog().profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: profile.capabilities };
  mount({ selection: profile.selection });
  fireEvent.change(await screen.findByRole("textbox", { name: input }), { target: { value: "acoustic jazz, piano" } });
  const mode = screen.getByRole<HTMLSelectElement>("combobox", { name: "Lyrics-Modus" });
  expect(mode.value).toBe("custom");
  expect([...mode.options].map(option => option.text)).toEqual(["Eigener Text", "Instrumental (experimentell)"]);
  expect(screen.getByRole("button", { name: supported })).toBeTruthy();
  expect(screen.queryByRole("button", { name: unsupported })).toBeNull();
  fireEvent.change(screen.getByRole("textbox", { name: "Lyrics" }), { target: { value: "The river carries on" } });
  fireEvent.change(mode, { target: { value: "experimental-instrumental" } });
  expect(screen.getByText(/Wortlose Stimmen und gelegentlich verständliche Wörter/)).toBeTruthy();
  expect(screen.queryByRole("textbox", { name: "Lyrics" })).toBeNull();
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "GENERIEREN" });
  expect(generate.disabled).toBe(false);
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests[0]).toMatchObject({ instrumental: true, lyrics: "", [field]: "acoustic jazz, piano" }));
  fireEvent.change(mode, { target: { value: "custom" } });
  expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Lyrics" }).value).toBe("The river carries on");
});

it("submits MIDI prompt and style independently without audio-only controls", async () => {
  const midi = { provider: "text2midi", synthesis: "text2midi", language: "flan-t5-base" };
  currentPolicy = { ...policy, backend: "cpu", available: true, capabilities: {
    output_kind: "midi", prompt: true, instrumental: true, lyrics: false, lyrics_required: false,
    bpm: false, analysis: false, advanced: false, min_duration: 0, max_duration: 0, max_variants: 1,
  } };
  mount({ selection: midi });
  const generate = await screen.findByRole("button", { name: "MIDI generieren" }) as HTMLButtonElement;
  expect(screen.getByRole("heading", { name: "MIDI-Komposition" })).toBeTruthy();
  expect(generate.disabled).toBe(true);
  expect(screen.queryByRole("slider", { name: "Länge" })).toBeNull();
  expect(screen.queryByRole("slider", { name: "Iterationen" })).toBeNull();
  fireEvent.change(screen.getByRole("slider", { name: "Max tokens" }), { target: { value: "768" } });
  const style = screen.getByRole("textbox", { name: "Stil" });
  expect(screen.queryByRole("textbox", { name: "Lyrics" })).toBeNull();
  const prompt = screen.getByRole("textbox", { name: "Prompt" });
  fireEvent.change(prompt, { target: { value: "  " } });
  expect(generate.disabled).toBe(true);
  fireEvent.change(style, { target: { value: "  巴萨诺瓦, jazz  " } });
  expect(generate.disabled).toBe(false);
  fireEvent.change(prompt, { target: { value: "  Slow piano waltz in A minor  " } });
  fireEvent.change(screen.getByRole("spinbutton", { name: "Seed" }), { target: { value: "133" } });
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toEqual({
    model_selection: midi, prompt: "  Slow piano waltz in A minor  ", style: "  巴萨诺瓦, jazz  ", seed: 133,
    title: "", instrumental: true, keep_caption: true, variants: 1, folder_id: null,
    text2midi: { max_tokens: 768 },
  });
  expect(screen.queryByRole("dialog")).toBeNull();
});

it.each([
  [catalogWithDiffRhythm2().profiles![0].selection, catalogWithDiffRhythm2().profiles![0].capabilities, "Prompt", "Stilbeschreibung"],
  [clipSelection, clipPolicy.capabilities!, "Beschreibung", "Stil"],
  [catalogWithMiniMax().profiles![0].selection, catalogWithMiniMax().profiles![0].capabilities, "Strukturierte Beschreibung", "Stil"],
] as const)("rolls a shared prompt for %j and leaves the style alone", async (model, capabilities, promptLabel, styleLabel) => {
  currentPolicy = { ...policy, available: true, capabilities };
  mount({ selection: model });
  const prompt = await screen.findByRole<HTMLTextAreaElement>("textbox", { name: promptLabel });
  const style = screen.getByRole<HTMLTextAreaElement>("textbox", { name: styleLabel });
  fireEvent.change(style, { target: { value: "piano" } });
  fireEvent.click(screen.getByRole("button", { name: "Zufälligen Prompt würfeln" }));
  expect(prompt.value).toMatch(/ introduces a .* mix with .+\.$/);
  expect(style.value).toBe("piano");
  expect(screen.queryByRole("button", { name: "Beispiele" })).toBeNull();
});
it("inserts an editable example with its style tags without generating", async () => {
  const { container } = mount();
  const user = userEvent.setup();
  const prompt = container.querySelector<HTMLTextAreaElement>("#generation-prompt")!;
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: /GENERIEREN/ });
  const pressedTags = () => [...container.querySelectorAll("#tagChips [aria-pressed=true]")].map(tag => tag.textContent);
  await waitFor(() => expect(generate.disabled).toBe(false));
  await user.click(screen.getByRole("button", { name: "Zufälligen Prompt würfeln" }));
  expect(screen.getByText("GENERATED")).toBeTruthy();
  await user.click(screen.getByRole("button", { name: "Beispiele" }));
  await user.click(screen.getByRole("menuitem", { name: "Indie Rock" }));
  expect(pressedTags()).toEqual(["rock", "guitar", "upbeat"]);
  await user.click(screen.getByRole("button", { name: "Beispiele" }));
  await user.click(screen.getByRole("menuitem", { name: "Lo-Fi" }));
  expect(prompt.value).toMatch(/^Relaxed lo-fi hip hop/);
  expect(pressedTags()).toEqual(["hip hop", "lo-fi", "chillout"]);
  expect(screen.queryByText("GENERATED")).toBeNull();
  expect(screen.queryByRole("button", { name: "Eigene Eingaben wiederherstellen" })).toBeNull();
  expect(requests).toEqual([]);
  await user.type(prompt, " Add rain.");
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0].prompt).toMatch(/^Relaxed lo-fi hip hop.* Add rain\.$/);
  expect(requests[0].style).toBe("lo-fi, hip hop, chillout");
});
it.each([
  { mode: "custom", instrumental: false },
  { mode: "experimental-instrumental", instrumental: true },
])("queues a MuLaCover remix in $mode only after choosing and approving a reference", async ({ mode, instrumental }) => {
  const profile = catalogWithMuLaCover().profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: profile.capabilities };
  const original = ipc.invoke.getMockImplementation()!;
  const id = "a".repeat(64);
  let picked = 0;
  ipc.invoke.mockImplementation((name, args) => {
    if (name !== "pick_reference_audio") return original(name, args);
    if (picked++ === 0) return Promise.resolve({ id, name: "Meine Aufnahme.wav" });
    return Promise.resolve({ id: "b".repeat(64), name: "Ersatz.wav" });
  });
  mount({ selection: profile.selection }, true);
  const pick = await screen.findByRole("button", {
    name: "WAV als Vorlage wählen",
    description: /Die Aufnahme dient als Vorlage für die Generierung/,
  });
  expect(pick.textContent).toBe("WAV als Vorlage wählen");
  expect(pick.previousElementSibling?.id).toBe("recBtn");
  expect(pick.closest("form")).toBeNull();
  const generate = screen.getByRole("button", { name: "GENERIEREN" });
  const form = generate.closest("form")!;
  const lyricsMode = screen.getByRole<HTMLSelectElement>("combobox", { name: "Lyrics-Modus" });
  expect(lyricsMode.value).toBe("custom");
  expect(screen.getByRole("option", { name: "Instrumental (experimentell)" })).toBeTruthy();
  expect(screen.getByRole("button", { name: "[Interlude]" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "[Pre-Chorus]" })).toBeNull();
  const draft = "[Verse]\nAm Ufer ist es leise";
  fireEvent.change(screen.getByRole("textbox", { name: "Prompt" }), { target: { value: "Slowly build to the chorus" } });
  fireEvent.change(screen.getByRole("textbox", { name: "Stil" }), { target: { value: "genre:[folk]; instrument:[piano]" } });
  fireEvent.change(screen.getByRole("textbox", { name: "Lyrics" }), { target: { value: draft } });
  if (instrumental) {
    fireEvent.change(lyricsMode, { target: { value: mode } });
    expect(screen.queryByRole("textbox", { name: "Lyrics" })).toBeNull();
  }
  fireEvent.submit(form);
  expect(requests).toHaveLength(0);
  const user = userEvent.setup();
  await user.tab();
  expect(document.activeElement).toBe(pick);
  await user.keyboard("{Enter}");
  expect(await screen.findByText("Meine Aufnahme.wav")).toBeTruthy();
  fireEvent.submit(form);
  expect(requests).toHaveLength(0);
  const rights = /Die Referenz gehört mir.*für diesen nichtkommerziellen Remix/;
  fireEvent.click(screen.getByRole("switch", { name: rights }));
  fireEvent.submit(form);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({
    model_selection: profile.selection,
    reference_audio: id,
    prompt: "Slowly build to the chorus",
    style: "genre:[folk]; instrument:[piano]",
    lyrics: instrumental ? "" : draft,
    instrumental,
  });
  fireEvent.click(pick);
  await screen.findByText("Ersatz.wav");
  expect(screen.getByRole<HTMLInputElement>("switch", { name: rights }).checked).toBe(false);
  fireEvent.submit(form);
  expect(requests).toHaveLength(1);
  if (instrumental) {
    fireEvent.change(lyricsMode, { target: { value: "custom" } });
    expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Lyrics" }).value).toBe(draft);
  }
});

it("keeps the CPU confirmation cancellable after a failed hardware probe and admits only one reduced request", async () => {
  currentPolicy = { ...policy, backend: "cpu" };
  mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.click(screen.getByText("Erweitert"));
  fireEvent.change(screen.getByRole("slider", { name: "Iterationen" }), { target: { value: "80" } });
  const production = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation((command: string, args: { refresh?: boolean }) => {
    if (command === "generation_policy" && args.refresh) return Promise.reject(new Error("probe unavailable"));
    return production(command, args);
  });
  const form = screen.getByRole("button", { name: "2× GENERIEREN" }).closest("form")!;
  fireEvent.submit(form); fireEvent.submit(form);
  await screen.findByRole("dialog");
  expect(requests).toHaveLength(0);
  fireEvent.click(screen.getByRole("button", { name: "Mit 30 starten" }));
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0].inference_steps).toBe(30);
  expect((screen.getByRole("slider", { name: "Iterationen" }) as HTMLInputElement).value).toBe("30");
});
it("does not admit generation when remembering the CPU choice fails and preserves the choice for retry", async () => {
  currentPolicy = { ...policy, backend: "cpu" };
  const production = ipc.invoke.getMockImplementation()!;
  let failSave = true;
  ipc.invoke.mockImplementation(async (command: string, args: { values?: { cpu_iteration_behavior: string } }) => {
    if (command === "save_settings") {
      if (failSave) throw new Error("disk full");
      return { cpu_iteration_behavior: args.values!.cpu_iteration_behavior };
    }
    return production(command, args);
  });
  mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.click(screen.getByText("Erweitert"));
  fireEvent.change(screen.getByRole("slider", { name: "Iterationen" }), { target: { value: "80" } });
  fireEvent.submit(screen.getByRole("button", { name: "2× GENERIEREN" }).closest("form")!);
  await screen.findByRole("dialog");
  fireEvent.click(screen.getByRole("switch", { name: "Diese Entscheidung merken" }));
  fireEvent.click(screen.getByRole("button", { name: "Trotzdem starten" }));
  await screen.findByRole("alert");
  expect(requests).toHaveLength(0);
  failSave = false;
  fireEvent.click(screen.getByRole("button", { name: "Trotzdem starten" }));
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0].inference_steps).toBe(80);
  expect(screen.queryByRole("dialog")).toBeNull();
});
it("serializes durable preference writes and flushes the newest numeric edit before closing", async () => {
  const production = ipc.invoke.getMockImplementation()!;
  let finish!: () => void;
  let persistedDuration = 90;
  const writes: number[] = [];
  ipc.invoke.mockImplementation(async (command: string, args: { values?: { duration: number } }) => {
    if (command !== "save_generation_form_preferences") return production(command, args);
    const duration = args.values!.duration; writes.push(duration);
    if (writes.length === 1) await new Promise<void>(resolve => { finish = resolve; });
    persistedDuration = duration;
  });
  let flush!: () => Promise<void>;
  mount({ onPreferencesFlush: value => { flush = value; } });
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  expect(writes).toEqual([]);
  fireEvent.change(screen.getByRole("slider", { name: "Länge" }), { target: { value: "100" } });
  await waitFor(() => expect(writes).toEqual([100]));
  fireEvent.change(screen.getByRole("slider", { name: "Länge" }), { target: { value: "105" } });
  fireEvent.change(screen.getByRole("slider", { name: "Länge" }), { target: { value: "110" } });
  expect(writes).toEqual([100]);
  await act(async () => { finish(); await flush(); });
  expect(persistedDuration).toBe(110);
  expect(writes).toEqual([100, 110]);
});
it("does not overwrite durable preferences after a failed read, including when the window closes", async () => {
  const production = ipc.invoke.getMockImplementation()!;
  let reads = 0, writes = 0;
  ipc.invoke.mockImplementation(async (command: string, args: unknown) => {
    if (command === "get_generation_form_preferences") { reads++; if (reads === 1) throw new Error("database busy"); return preferences; }
    if (command === "save_generation_form_preferences") { writes++; return; }
    return production(command, args);
  });
  let flush!: () => Promise<void>;
  mount({ onPreferencesFlush: value => { flush = value; } });
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.click(screen.getByText("Erweitert"));
  expect((screen.getByRole("slider", { name: "Iterationen" }) as HTMLInputElement).value).toBe("80");
  expect(screen.getByText("Die Formularwerte konnten nicht geladen oder gespeichert werden. Bei der nächsten Änderung oder beim Schließen wird das Speichern erneut versucht.")).toBeTruthy();
  await act(async () => { await flush(); });
  expect(reads).toBe(2); expect(writes).toBe(0);
});
it.each([80,91,100,120,200])("preserves a stored %s-step preference until an explicit reset uses current model defaults", async steps => {
  const production = ipc.invoke.getMockImplementation()!;
  const saved: unknown[] = [];
  ipc.invoke.mockImplementation(async (command: string, args: { values?: unknown }) => {
    if (command === "get_generation_form_preferences") return { ...preferences, inference_steps: steps };
    if (command === "save_generation_form_preferences") { saved.push(args.values); return; }
    return production(command, args);
  });
  let flush!: () => Promise<void>;
  mount({ onPreferencesFlush: value => { flush = value; } });
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.click(screen.getByText("Erweitert"));
  expect((screen.getByRole("slider", { name: "Iterationen" }) as HTMLInputElement).value).toBe(String(steps));
  expect(saved).toEqual([]);
  fireEvent.change(screen.getByLabelText("Titel"), { target: { value: "Previous title" } });
  fireEvent.change(screen.getByLabelText("Prompt"), { target: { value: "Previous idea" } });
  fireEvent.click(screen.getByRole("button", { name: "Neuer Song…" }));
  await act(async () => { await flush(); });
  expect(saved.at(-1)).toEqual({ ...preferences, inference_steps: 80 });
  expect((screen.getByLabelText("Titel") as HTMLInputElement).value).toBe("");
  expect((screen.getByLabelText("Prompt") as HTMLTextAreaElement).value).toBe("");
});
it("keeps generated prompt text, edited style and accessible descriptions across all twelve languages", async () => {
  mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.submit(screen.getByRole("button", { name: "2× GENERIEREN" }).closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  const prompt = (screen.getByLabelText("Prompt") as HTMLTextAreaElement).value;
  expect(prompt).not.toBe("");
  fireEvent.change(screen.getByLabelText("Stil"), { target: { value: "quiet piano" } });
  for (const language of Object.keys(LANGS) as (keyof typeof LANGS)[]) {
    act(() => setLang(language));
    const texts = I18N[language] as Record<string, unknown>;
    const field = screen.getByLabelText(texts.prompt as string) as HTMLTextAreaElement;
    const hint = texts.prompt_style_combined_hint as string;
    expect(hint).toBeTruthy();
    expect(screen.getByText(hint)).toBeTruthy();
    expect(screen.getByRole("textbox", { name: texts.prompt as string, description: hint })).toBe(field);
    expect(screen.getByRole("textbox", { name: texts.style as string, description: hint })).toBeTruthy();
    expect(document.documentElement.lang).toBe(language);
    expect(field.value).toBe(prompt);
    expect(screen.getByText("GENERATED").title).toBe(texts.prompt_generated);
    expect(screen.getByText("GENERATED").getAttribute("aria-label")).toBe(texts.prompt_generated);
  }
  expect((document.querySelector('[name="style"]') as HTMLTextAreaElement).value).toBe("quiet piano");
});
it.each(["", " \n\t "])("keeps blank prompt %j when style was supplied", async prompt => {
  mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.change(screen.getByLabelText("Prompt"), { target: { value: prompt } });
  fireEvent.change(screen.getByLabelText("Stil"), { target: { value: "trip hop, piano" } });
  fireEvent.change(screen.getByRole("slider", { name: "Versionen" }), { target: { value: "4" } });
  fireEvent.submit(screen.getByRole("button", { name: "4× GENERIEREN" }).closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ style: "trip hop, piano", variants: 4, prompt });
  expect(screen.queryByText("GENERATED")).toBeNull();
});
it("preserves an explicit prompt byte for byte and blocks settings-time generation without filling it", async () => {
  const view = mount({ settingsBlocked: true });
  await waitFor(() => expect(document.querySelector("#genForm")!.getAttribute("aria-busy")).toBe("false"));
  fireEvent.submit(document.querySelector("#genForm")!);
  expect(requests).toHaveLength(0); expect((screen.getByLabelText("Prompt") as HTMLTextAreaElement).value).toBe("");
  view.changeProps({ settingsBlocked: false });
  const prompt = "  Meine Idee: Regen über Berlin.\nEin leiser Chor.  ";
  fireEvent.change(screen.getByLabelText("Prompt"), { target: { value: prompt } });
  fireEvent.submit(document.querySelector("#genForm")!);
  await waitFor(() => expect(requests).toHaveLength(1)); expect(requests[0].prompt).toBe(prompt); expect(screen.queryByText("GENERATED")).toBeNull();
});
it("keeps microphone analysis from replacing the user's chosen title, style and duration", async () => {
  const view = mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.change(screen.getByLabelText("Titel"), { target: { value: "My idea" } });
  fireEvent.change(screen.getByLabelText("Stil"), { target: { value: "quiet piano" } });
  view.changeProps({ analysis: { values: { caption: "energetic synthesizer", prompt: "A rising melody", duration: 201, bpm: 120, keyscale: "B minor" }, revision: 1, microphone: true } });
  expect((screen.getByLabelText("Titel") as HTMLInputElement).value).toBe("My idea");
  expect((screen.getByLabelText("Stil") as HTMLTextAreaElement).value).toBe("quiet piano");
  expect((screen.getByRole("slider", { name: "Länge" }) as HTMLInputElement).value).toBe("90");
  expect((screen.getByLabelText("Prompt") as HTMLTextAreaElement).value).toBe("energetic synthesizer");
  view.changeProps({ analysis: { values: { caption: "energetic synthesizer", duration: 201, bpm: 120 }, revision: 2 } });
  expect((screen.getByRole("slider", { name: "Länge" }) as HTMLInputElement).value).toBe("200");
});
it.each([[120,"sft.gguf",120],[0,"turbo.gguf",8]] as const)("reuses historical %s-step %s parameters without mutating history", async (steps, synthesis, expected) => {
  const historicalSelection = { ...selection, synthesis };
  const song = { id: "saved", title: "Historical song", seed: 42, params: Object.freeze({ caption: "quiet piano", lyrics: "[Instrumental]", inference_steps: steps, model_selection: historicalSelection }), } as Song;
  const chosen: unknown[] = [];
  const view = mount({ onSelectionChange: value => chosen.push(value) });
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  view.changeProps({ reuse: { song, revision: 1 } });
  expect((screen.getByRole("slider", { name: "Iterationen" }) as HTMLInputElement).value).toBe(String(expected));
  expect((screen.getByLabelText("Stil") as HTMLTextAreaElement).value).toBe("quiet piano");
  expect(chosen).toEqual([historicalSelection]); expect(song.params.inference_steps).toBe(steps);
  expect(screen.queryByText("GENERATED")).toBeNull();
});
it.each([true,false])("uses instrumental=%s when rolling an automatic prompt", async instrumental => {
  mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  if (!instrumental) {
    fireEvent.click(document.querySelector("#lyricsBox summary")!);
    fireEvent.change(screen.getByRole("combobox", { name: "Lyrics-Modus" }), { target: { value: "automatic" } });
  }
  fireEvent.submit(document.querySelector("#genForm")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ instrumental, prompt: expect.stringMatching(instrumental ? / answers .* The climax / : / sings .* The chorus /) });
});
it.each(["collapsed", "reopened"] as const)("submits custom lyrics and their language with the lyrics panel %s", async state => {
  const { container } = mount();
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "2× GENERIEREN" });
  await waitFor(() => expect(generate.disabled).toBe(false));
  const panel = container.querySelector<HTMLDetailsElement>("#lyricsBox")!;
  const summary = panel.querySelector("summary")!;
  fireEvent.click(summary);
  expect(panel.open).toBe(true);
  fireEvent.change(screen.getByRole("combobox", { name: "Lyrics-Modus" }), { target: { value: "custom" } });
  const field = screen.getByRole("textbox", { name: "Lyrics" });
  const lyrics = "[verse]\nSous la pluie, je chante.";
  fireEvent.focus(field);
  fireEvent.change(field, { target: { value: lyrics } });
  fireEvent.change(screen.getByRole("combobox", { name: I18N.de.language_aria }), { target: { value: "fr" } });
  fireEvent.click(summary);
  expect(panel.open).toBe(false);
  if (state === "reopened") {
    fireEvent.click(summary);
    expect(panel.open).toBe(true);
    expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Lyrics" }).value).toBe(lyrics);
    expect(screen.getByRole<HTMLSelectElement>("combobox", { name: I18N.de.language_aria }).value).toBe("fr");
  }
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ instrumental: false, lyrics, vocal_language: "fr" });
});
it("submits automatic vocals with empty lyrics after collapsing the lyrics panel", async () => {
  const { container } = mount();
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "2× GENERIEREN" });
  await waitFor(() => expect(generate.disabled).toBe(false));
  const panel = container.querySelector<HTMLDetailsElement>("#lyricsBox")!;
  const summary = panel.querySelector("summary")!;
  fireEvent.click(summary);
  fireEvent.change(screen.getByRole("combobox", { name: "Lyrics-Modus" }), { target: { value: "automatic" } });
  expect(screen.queryByRole("textbox", { name: "Lyrics" })).toBeNull();
  expect(screen.getByText(/beim Generieren mit lm/)).toBeTruthy();
  fireEvent.change(screen.getByRole("combobox", { name: I18N.de.language_aria }), { target: { value: "es" } });
  fireEvent.click(summary);
  expect(panel.open).toBe(false);
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ instrumental: false, lyrics: "", vocal_language: "es" });
});
it("submits an explicit instrumental selection after collapsing and reopening the lyrics panel", async () => {
  const { container } = mount();
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "2× GENERIEREN" });
  await waitFor(() => expect(generate.disabled).toBe(false));
  const summary = container.querySelector("#lyricsBox summary")!;
  fireEvent.click(summary);
  const mode = screen.getByRole("combobox", { name: "Lyrics-Modus" });
  fireEvent.change(mode, { target: { value: "custom" } });
  const field = screen.getByRole("textbox", { name: "Lyrics" });
  fireEvent.focus(field);
  fireEvent.change(field, { target: { value: "[verse]\nI used to sing." } });
  fireEvent.change(screen.getByRole("combobox", { name: I18N.de.language_aria }), { target: { value: "fr" } });
  fireEvent.change(mode, { target: { value: "instrumental" } });
  fireEvent.click(summary);
  fireEvent.click(summary);
  expect(screen.queryByRole("textbox", { name: "Lyrics" })).toBeNull();
  fireEvent.submit(generate.form!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ instrumental: true, lyrics: "", vocal_language: "" });
});
it("retains the automatic prompt through admission failure and retry", async () => {
  const production = ipc.invoke.getMockImplementation()!;
  let fail = true;
  ipc.invoke.mockImplementation(async (command: string, args: unknown) => {
    if (command === "generate" && fail) throw new Error("Engine unavailable");
    return production(command, args);
  });
  mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.submit(document.querySelector("#genForm")!);
  await screen.findByRole("alert");
  const prompt = (screen.getByLabelText("Prompt") as HTMLTextAreaElement).value;
  expect(screen.getByText("GENERATED")).toBeTruthy(); fail = false;
  fireEvent.submit(document.querySelector("#genForm")!);
  await waitFor(() => expect(requests).toHaveLength(1)); expect(requests[0].prompt).toBe(prompt);
});
it("shows warning text and risk semantics at 30 steps outside the collapsed advanced controls", async () => {
  currentPolicy = { ...policy, backend: "cpu" }; mount();
  await screen.findByText("Die App geht für die Klangerzeugung von der CPU aus. Mehr als 30 Iterationen können die Generierung deutlich verlängern. Für einen ersten Versuch empfehlen wir 30 Iterationen und 10 Sekunden Musik.");
  const warning = document.querySelector("#cpuGenerationWarning")!;
  expect(document.querySelector("#advBox")!.contains(warning)).toBe(false);
  fireEvent.click(screen.getByText("Erweitert"));
  const slider = screen.getByRole("slider", { name: "Iterationen" });
  expect(slider.getAttribute("aria-describedby")).toBe("cpuGenerationWarning");
  fireEvent.change(slider, { target: { value: "29" } });
  expect(document.querySelector("#cpuGenerationWarning")).toBeNull();
  expect(slider.hasAttribute("aria-describedby")).toBe(false);
});
it("keeps a failed preference write available for retry on close after subsequent edits", async () => {
  const production = ipc.invoke.getMockImplementation()!;
  let fail = true;
  let persisted: unknown;
  ipc.invoke.mockImplementation(async (command: string, args: { values?: unknown }) => {
    if (command === "save_generation_form_preferences") { if (fail) throw new Error("Disk full"); persisted = args.values; return; }
    return production(command, args);
  });
  let flush!: () => Promise<void>;
  mount({ onPreferencesFlush: value => { flush = value; } });
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.change(screen.getByRole("slider", { name: "Länge" }), { target: { value: "600" } });
  await screen.findByText("Die Formularwerte konnten nicht geladen oder gespeichert werden. Bei der nächsten Änderung oder beim Schließen wird das Speichern erneut versucht.");
  fireEvent.change(screen.getByRole("slider", { name: "Versionen" }), { target: { value: "4" } });
  await act(async () => { await Promise.resolve(); }); fail = false;
  await act(async () => { await flush(); });
  expect(persisted).toEqual({ ...preferences, duration: 600, variants: 4 });
  expect(document.querySelector("#genPreferencesError")).toBeNull();
});
it("bounds older out-of-range song parameters to the visible controls before generation", async () => {
  const song = { id: "old", title: "Old parameters", seed: 42, params: { duration: 900, bpm: 250, lm_temperature: 2, inference_steps: 80, lyrics: "[Instrumental]" } } as Song;
  const view = mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  view.changeProps({ reuse: { song, revision: 1 } });
  fireEvent.submit(document.querySelector("#genForm")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ duration: 600, bpm: 200, lm_temperature: 1.5 });
  expect(song.params.duration).toBe(900);
});

it.each([[30, 0], [123.7, 124], [250, 200]])("normalizes analyzed %s BPM before saving preferences and generating", async (bpm, expected) => {
  let flush!: () => Promise<void>;
  const view = mount({ onPreferencesFlush: value => { flush = value; } });
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.change(screen.getByRole("slider", { name: "BPM" }), { target: { value: "90" } });
  view.changeProps({ analysis: { values: { caption: "a calm piano", prompt: "unrelated engine prompt", bpm }, revision: 1 } });
  await act(async () => { await flush(); });
  const writes = ipc.invoke.mock.calls.filter(([command]) => command === "save_generation_form_preferences");
  expect(writes.at(-1)?.[1]).toEqual({ values: { ...preferences, bpm: expected } });
  expect(screen.getByRole("slider", { name: "BPM" }).getAttribute("aria-valuetext")).toBe(expected ? `${expected} BPM` : "Auto");
  fireEvent.submit(document.querySelector("#genForm")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ prompt: "a calm piano", bpm: expected });
});
it.each(["[Instrumental]", "  [instrumental]  "])("recognizes manually typed %s as instrumental in both hint and payload", async lyrics => {
  mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.click(document.querySelector("#lyricsBox summary")!);
  fireEvent.change(screen.getByRole("combobox", { name: "Lyrics-Modus" }), { target: { value: "custom" } });
  const field = screen.getByRole("textbox", { name: "Lyrics" });
  fireEvent.change(field, { target: { value: lyrics } });
  expect(screen.getByRole("textbox", { name: "Lyrics" })).toBe(field);
  fireEvent.blur(field);
  expect(document.querySelector("#lyricsHint")!.textContent).toBe("Instrumental");
  fireEvent.submit(document.querySelector("#genForm")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ instrumental: true, lyrics: "", vocal_language: "" });
});
it("updates the queued announcement from backend snapshots and clears it once no songs are queued", async () => {
  const original = ipc.invoke.getMockImplementation()!;
  let queued = 2;
  ipc.invoke.mockImplementation(async (command, args) => command === "queue" ? { queued, running: [], active: false, progress: null, library: { count: 0, bytes: 0 } } : original(command, args));
  const view = mount();
  await waitFor(() => expect((screen.getByRole("button", { name: "2× GENERIEREN" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.submit(document.querySelector("#genForm")!);
  await screen.findByText("2 Song(s) in der Warteschlange");
  queued = 1;
  await act(async () => { await view.client.invalidateQueries({ queryKey: ["queue"] }); });
  await screen.findByText("1 Song(s) in der Warteschlange");
  queued = 0;
  await act(async () => { await view.client.invalidateQueries({ queryKey: ["queue"] }); });
  await waitFor(() => expect(screen.queryByText(/Song\(s\) in der Warteschlange/)).toBeNull());
});

it.each([["yue2", "Maximale Dauer", 360], ["heartmula", "Länge", 240]] as const)("submits only the supported %s controls and preserves ACE-Step duration preferences", async (provider, durationLabel, maxDuration) => {
  const nativeProfile = catalogWithNativeProfiles().profiles!.find(profile => profile.selection.provider === provider)!;
  currentPolicy = { ...policy, backend: "unknown", available: true, capabilities: nativeProfile.capabilities };
  mount({ selection: nativeProfile.selection });
  const style = await screen.findByRole("textbox", { name: "Stil-Tags" });
  const lyrics = screen.getByRole("textbox", { name: "Lyrics" });
  const prompt = screen.getByRole("textbox", { name: "Prompt" });
  expect(screen.queryByRole("slider", { name: "BPM" })).toBeNull();
  expect(screen.queryByRole("slider", { name: "Iterationen" })).toBeNull();
  const generate = screen.getByRole("button", { name: "GENERIEREN" }) as HTMLButtonElement;
  expect(generate.disabled).toBe(true);
  fireEvent.change(style, { target: { value: "soul, piano" } });
  fireEvent.change(prompt, { target: { value: "A sparse intro" } });
  fireEvent.change(lyrics, { target: { value: "[verse]\nThe rain is falling" } });
  const duration = screen.getByRole("slider", { name: durationLabel }) as HTMLInputElement;
  expect(Number(duration.min)).toBe(nativeProfile.capabilities.min_duration);
  expect(Number(duration.max)).toBe(maxDuration);
  fireEvent.change(duration, { target: { value: String(maxDuration) } });
  fireEvent.change(screen.getByRole("spinbutton", { name: provider === "yue2" ? "Audio-Seed" : "Seed" }), { target: { value: "123" } });
  fireEvent.submit(generate.closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toEqual({
    model_selection: nativeProfile.selection, folder_id: null, title: "", prompt: "A sparse intro", style: "soul, piano",
    lyrics: "[verse]\nThe rain is falling", duration: maxDuration, seed: 123,
    variants: 1, instrumental: false, keep_caption: true,
  });
  expect(ipc.invoke.mock.calls.some(([command]) => command === "save_generation_form_preferences")).toBe(false);
  expect(screen.queryByRole("dialog")).toBeNull();
});

it("lets YuE2 queue an instrumental without lyrics and keeps the vocal draft when switching back", async () => {
  const profile = catalogWithNativeProfiles().profiles!.find(profile => profile.selection.provider === "yue2")!;
  currentPolicy = { ...policy, available: true, capabilities: profile.capabilities };
  mount({ selection: profile.selection });
  fireEvent.change(await screen.findByRole("textbox", { name: "Stil-Tags" }), { target: { value: "lofi piano" } });
  const lyrics = "[verse]\nWe walk home";
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "GENERIEREN" });
  expect(generate.disabled).toBe(true);
  fireEvent.change(screen.getByRole("textbox", { name: "Lyrics" }), { target: { value: lyrics } });
  const mode = screen.getByRole<HTMLSelectElement>("combobox", { name: "Lyrics-Modus" });
  expect([...mode.options].map(option => option.value)).toEqual(["custom", "instrumental"]);
  fireEvent.change(mode, { target: { value: "instrumental" } });
  expect(screen.queryByRole("textbox", { name: "Lyrics" })).toBeNull();
  fireEvent.change(mode, { target: { value: "custom" } });
  expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Lyrics" }).value).toBe(lyrics);
  fireEvent.change(mode, { target: { value: "instrumental" } });
  expect(generate.disabled).toBe(false);
  fireEvent.submit(generate.closest("form")!);
  await waitFor(() => expect(requests[0]).toMatchObject({ instrumental: true, lyrics: "", style: "lofi piano" }));
});

it("enables YuE2 file analysis through ACE-Step and merges the result into styles", async () => {
  const profile = catalogWithNativeProfiles().profiles!.find(profile => profile.selection.provider === "yue2")!;
  currentPolicy = { ...policy, available: true, analysis_available: true, capabilities: profile.capabilities };
  const original = ipc.invoke.getMockImplementation()!;
  ipc.invoke.mockImplementation((command, args) => {
    if (command === "dialog_directory") return Promise.resolve("/audio");
    if (command === "pick_and_analyze_audio") return Promise.resolve({ caption: "A jazz piano trio", bpm: 97, lyrics: "Words from the recording" });
    return original(command, args);
  });
  mount({ selection: profile.selection }, true);
  const style = await screen.findByRole<HTMLInputElement>("textbox", { name: "Stil-Tags" });
  const lyrics = screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Lyrics" });
  fireEvent.change(style, { target: { value: "warm" } });
  fireEvent.change(lyrics, { target: { value: "My lyrics" } });
  const pick = await waitFor(() => {
    const button = screen.getByRole<HTMLButtonElement>("button", { name: "Audiodatei analysieren" });
    expect(button.disabled).toBe(false);
    return button;
  });
  fireEvent.click(pick);
  await waitFor(() => expect(style.value).toBe("warm, jazz, piano, 97 bpm"));
  expect(lyrics.value).toBe("My lyrics");
  expect(ipc.invoke).toHaveBeenCalledWith("pick_and_analyze_audio", expect.objectContaining({ selection: profile.selection }));
});

it("queues multiple YuE2 versions with independent planning and synthesis controls", async () => {
  const profile = catalogWithNativeProfiles().profiles!.find(profile => profile.selection.provider === "yue2")!;
  currentPolicy = { ...policy, available: true, capabilities: profile.capabilities };
  mount({ selection: profile.selection });
  fireEvent.change(await screen.findByRole("textbox", { name: "Stil-Tags" }), { target: { value: "lofi, upright piano" } });
  fireEvent.change(screen.getByRole("combobox", { name: "Lyrics-Modus" }), { target: { value: "instrumental" } });
  const versions = screen.getByRole<HTMLInputElement>("slider", { name: "Versionen" });
  expect(versions.value).toBe("1");
  expect(versions.max).toBe("10");
  fireEvent.change(versions, { target: { value: "3" } });
  const user = userEvent.setup();
  const advanced = screen.getByText("Erweitert");
  await user.click(advanced);
  const groups = within(advanced.closest("details")!);
  expect(groups.getByText("Partitur und Planung")).toBeTruthy();
  expect(groups.getByText("Partitur-Sampling")).toBeTruthy();
  fireEvent.change(screen.getByLabelText("Planungs-Seed"), { target: { value: "99" } });
  await user.click(groups.getByText("Synthese"));
  fireEvent.change(screen.getByLabelText("Syntheseschritte"), { target: { value: "16" } });
  fireEvent.change(screen.getByLabelText("Partiturplanung"), { target: { value: "melody" } });
  fireEvent.change(screen.getByLabelText("Guidance (CFG)"), { target: { value: "1.25" } });
  const samplingSummary = groups.getByText("Audio-Token-Sampling");
  await user.click(samplingSummary);
  const sampling = within(samplingSummary.closest("details")!);
  fireEvent.change(sampling.getByRole("slider", { name: "Top-p" }), { target: { value: "0.83" } });
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "3× GENERIEREN" });
  expect(generate.disabled).toBe(false);
  fireEvent.submit(generate.closest("form")!);
  await waitFor(() => expect(requests[0]).toMatchObject({
    seed: -1, instrumental: true, variants: 3,
    yue2: { lm_seed: 99, steps: 16, cot: "melody", cfg_scale: 1.25, semantic_sampling: { top_p: 0.83 } },
  }));
  expect(requests[0].inference_steps).toBeUndefined();
  fireEvent.change(screen.getByLabelText("Partiturplanung"), { target: { value: "off" } });
  await waitFor(() => expect(generate.disabled).toBe(true));
  expect(screen.getByText(/Wähle für eine ABC-Partitur/)).toBeTruthy();
});

it("scores ordered stills together and applies only the chosen instrumental suggestion", async () => {
  const convert = vi.spyOn(sceneImages, "prepareFrame").mockImplementation(async file => file.name === "a.png" ? "AAAA" : "BBBB");
  const original = ipc.invoke.getMockImplementation()!;
  const suggestions = [
    { prompt: "Calm harp", style: "acoustic folk", bpm: 86, timesignature: "3" },
    { prompt: "Slow pulse", style: "synthwave", bpm: 92, timesignature: "4" },
  ];
  ipc.invoke.mockImplementation(async (name, args) => {
    if (name === "get_generation_form_preferences") return { ...preferences, lm_temperature: 0.8 };
    if (name === "model_catalog") return { vision_model: { enabled: true, verified: true, runtime_available: true } };
    if (name === "suggest_music_from_images") return { suggestions };
    return original(name, args);
  });
  const { container } = mount();
  const user = userEvent.setup();
  const open = await screen.findByRole<HTMLButtonElement>("button", { name: "Musik aus Bildern" });
  await waitFor(() => expect(open.disabled).toBe(false));
  expect(open.closest(".lblrow")?.querySelector("label")?.htmlFor).toBe("generation-prompt");
  const prompt = container.querySelector<HTMLTextAreaElement>("#generation-prompt")!;
  fireEvent.change(prompt, { target: { value: "Mein Entwurf" } });
  await user.click(open);
  const input = await screen.findByLabelText("Bilder auswählen");
  await user.upload(input, ["a.png", "b.png"].map(name => new File(["photo"], name, { type: "image/png" })));
  await waitFor(() => expect(convert).toHaveBeenCalledTimes(2));
  await user.click(await screen.findByRole("button", { name: "Nach vorn · 2" }));
  await user.click(screen.getByRole("button", { name: "Musik vorschlagen" }));
  const apply = await screen.findByRole("button", { name: "B übernehmen" });
  expect(ipc.invoke).toHaveBeenCalledWith("suggest_music_from_images", {
    request: { frames: ["BBBB", "AAAA"], duration: 90 }, requestId: expect.any(String),
  });
  expect(prompt.value).toBe("Mein Entwurf");
  await user.click(apply);
  expect(prompt.value).toBe("Slow pulse");
  expect(requests).toEqual([]);
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: /GENERIEREN/ });
  expect(generate.disabled).toBe(false);
  await user.click(generate);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ ...suggestions[1], instrumental: true, duration: 90 });
});

it("offers Flash quality levels that set the same steps as the advanced settings", async () => {
  const flash = catalogWithFlash(null).profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: flash.capabilities };
  const view = mount({ selection: flash.selection });
  const user = userEvent.setup();
  const level = (name: string) => screen.getByRole<HTMLInputElement>("radio", { name });
  expect((await screen.findByRole<HTMLInputElement>("radio", { name: "Standard" })).checked).toBe(true);
  await user.click(level("Extra hoch"));
  expect(level("Extra hoch").checked).toBe(true);
  const steps = view.container.querySelector<HTMLInputElement>('input[name="inference_steps"]')!;
  expect(steps.value).toBe("32");
  fireEvent.change(steps, { target: { value: "40" } });
  expect(screen.getAllByRole<HTMLInputElement>("radio").some(radio => radio.name === "flash_quality" && radio.checked)).toBe(false);
  expect(screen.getByText("Eigener Wert aus den erweiterten Einstellungen: 40 Schritte")).toBeTruthy();
  await user.click(level("Schnell"));
  fireEvent.change(screen.getByRole("textbox", { name: /Prompt/ }), { target: { value: "warm soul" } });
  fireEvent.change(screen.getByRole("textbox", { name: "Lyrics" }), { target: { value: "[Verse]\nBonjour" } });
  fireEvent.submit(view.container.querySelector("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0].inference_steps).toBe(8);

  currentPolicy = policy;
  view.client.clear();
  view.changeProps({ selection });
  await waitFor(() => expect(screen.queryByRole("radio", { name: "Extra hoch" })).toBeNull());
});

it("keeps the Flash quality when the method changes and starts a new method at the standard level", async () => {
  const flash = catalogWithFlash(null).profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: flash.capabilities };
  const view = mount({ selection: flash.selection });
  const user = userEvent.setup();
  const level = (name: string) => screen.getByRole<HTMLInputElement>("radio", { name });
  const steps = () => view.container.querySelector<HTMLInputElement>('input[name="inference_steps"]')!.value;
  const method = (value: string) => fireEvent.change(screen.getByRole("combobox", { name: "Verfahren", hidden: true }), { target: { value } });
  expect((await screen.findByRole<HTMLInputElement>("radio", { name: "Standard" })).checked).toBe(true);
  method("euler");
  expect([level("Standard").checked, steps()]).toEqual([true, "32"]);
  await user.click(level("Hoch"));
  method("ab3");
  expect([level("Hoch").checked, steps()]).toEqual([true, "47"]);
  fireEvent.change(screen.getByRole("textbox", { name: /Prompt/ }), { target: { value: "warm soul" } });
  fireEvent.change(screen.getByRole("textbox", { name: "Lyrics" }), { target: { value: "[Verse]\nBonjour" } });
  fireEvent.submit(view.container.querySelector("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ inference_steps: 47, flash: { sampler: "ab3" } });
});

it("keeps the quality of every Flash engine when the method changes in another one", async () => {
  const flash = catalogWithFlash(null).profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: flash.capabilities };
  const view = mount({ selection: flash.selection });
  const checked = (name: string) => screen.getByRole<HTMLInputElement>("radio", { name }).checked;
  const steps = () => view.container.querySelector<HTMLInputElement>('input[name="inference_steps"]')?.value;
  await userEvent.setup().click(await screen.findByRole("radio", { name: "Extra hoch" }));
  expect(steps()).toBe("32");
  view.changeProps({ selection: { ...flash.selection, synthesis: "ace-music-flash-mlx-8bit" } });
  await waitFor(() => expect(checked("Standard")).toBe(true));
  fireEvent.change(screen.getByRole("combobox", { name: "Verfahren", hidden: true }), { target: { value: "euler" } });
  view.changeProps({ selection: flash.selection });
  await waitFor(() => expect([checked("Extra hoch"), steps()]).toEqual([true, "64"]));
});

it("drops a saved guidance scale where the Flash engine offers none", async () => {
  const flash = catalogWithFlash(null).profiles![0];
  const { cfg_scale: _cfg, ...inference } = flash.capabilities.inference!;
  currentPolicy = { ...policy, available: true, capabilities: { ...flash.capabilities, inference } };
  const song = flashSong({ lyrics: "[Verse]\nOld words", params: { model_selection: flash.selection, style: "folk", lyrics: "[Verse]\nOld words", instrumental: false, duration: 60, cfg_scale: 2 } });
  const view = mount({ selection: flash.selection, reuse: { song, revision: 1 } });
  const text = await screen.findByRole<HTMLTextAreaElement>("textbox", { name: "Lyrics" });
  await waitFor(() => expect(text.value).toBe("[Verse]\nOld words"));
  expect(view.container.querySelector('input[name="cfg_scale"]')).toBeNull();
  fireEvent.submit(text.form!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).not.toHaveProperty("cfg_scale");
});

it("keeps Flash options apart from other engines and sends only documented fields", async () => {
  const flash = catalogWithFlash(null).profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: flash.capabilities };
  const view = mount({ selection: flash.selection });
  const user = userEvent.setup();
  fireEvent.change(await screen.findByRole("textbox", { name: /Prompt/ }), { target: { value: "warm soul" } });
  const generate = screen.getByRole<HTMLButtonElement>("button", { name: "GENERIEREN" });
  expect(generate.disabled).toBe(true);
  fireEvent.change(screen.getByRole("textbox", { name: "Lyrics" }), { target: { value: "[Verse]\nBonjour" } });
  expect(screen.queryByRole("slider", { name: "BPM" })).toBeNull();
  await user.click(screen.getByRole("switch", { name: "Länge vom Modell bestimmen lassen" }));
  await user.click(screen.getByText("Erweitert"));
  expect(screen.getByText("Diese Werte lenken die Songplanung. Das Modell kann davon abweichen.")).toBeTruthy();
  fireEvent.change(screen.getByRole("spinbutton", { name: "Tempo (BPM)", hidden: true }), { target: { value: "92" } });
  const score = screen.getByRole("textbox", { name: "Eigene ABC-Partitur", hidden: true });
  fireEvent.change(score, { target: { value: "CDEF" } });
  expect(screen.getByText(/Prüfe die ABC-Partitur/)).toBeTruthy();
  expect(generate.disabled).toBe(true);
  fireEvent.change(score, { target: { value: "K:C\nCDEF|" } });
  fireEvent.submit(generate.closest("form")!);
  await waitFor(() => expect(requests).toHaveLength(1));
  expect(requests[0]).toMatchObject({ model_selection: flash.selection, instrumental: false, lyrics: "[Verse]\nBonjour", inference_steps: 16, cfg_scale: 1,
    flash: { auto_duration: true, bpm: 92, score: "K:C\nCDEF|" } });
  for (const field of ["bpm", "keyscale", "timesignature", "lm_temperature", "lora"]) expect(requests[0]).not.toHaveProperty(field);

  currentPolicy = policy;
  view.client.clear();
  view.changeProps({ selection });
  await waitFor(() => expect(screen.queryByRole("switch", { name: "Länge vom Modell bestimmen lassen" })).toBeNull());
  currentPolicy = { ...policy, available: true, capabilities: flash.capabilities };
  view.changeProps({ selection: flash.selection });
  expect((await screen.findByRole<HTMLInputElement>("switch", { name: "Länge vom Modell bestimmen lassen" })).checked).toBe(true);
});

it("prepares a linked Flash version, focuses the field to change and waits for the user", async () => {
  const flash = catalogWithFlash(null).profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: flash.capabilities };
  const song = flashSong({ lyrics: "[Verse]\nOld words", params: { model_selection: flash.selection, style: "folk", lyrics: "[Verse]\nOld words", instrumental: false, duration: 60 } });
  const view = mount();
  const lyrics = { song: flashVersion(song, "lyrics", "de"), revision: 1, focus: "lyrics" as const };
  view.changeProps({ reuse: lyrics });
  view.changeProps({ reuse: lyrics, selection: flash.selection });
  const text = await screen.findByRole<HTMLTextAreaElement>("textbox", { name: "Lyrics" });
  await waitFor(() => expect(document.activeElement).toBe(text));
  expect(text.value).toBe("[Verse]\nOld words");
  expect(screen.getByText(/Es entsteht eine neue Aufnahme/)).toBeTruthy();
  expect(requests).toEqual([]);
  fireEvent.change(text, { target: { value: "[Verse]\nNew words" } });
  expect(document.activeElement).toBe(text);
  fireEvent.submit(text.form!);
  await waitFor(() => expect(requests[0]).toMatchObject({ title: "Harbour (Neuer Text)", style: "folk", lyrics: "[Verse]\nNew words", duration: 60, seed: -1,
    flash: { score: "X:1\nK:C\nCDEF|", source_song_id: "song" } }));

  view.changeProps({ reuse: { song: flashVersion(song, "style", "de"), revision: 2, focus: "style" }, selection: flash.selection });
  await waitFor(() => expect(document.activeElement?.getAttribute("name")).toBe("style"));
  fireEvent.click(screen.getByRole("button", { name: "Partitur entfernen", hidden: true }));
  expect(screen.queryByText(/Es entsteht eine neue Aufnahme/)).toBeNull();
});

it("prepares a linked YuE2 recording of a Flash score and drops the link with the score or another song", async () => {
  const profile = catalogWithNativeProfiles().profiles!.find(item => item.selection.provider === "yue2")!;
  currentPolicy = { ...policy, available: true, capabilities: profile.capabilities };
  const source = flashSong({ lyrics: "[Verse]\nWords", params: { style: "folk", lyrics: "[Verse]\nWords", instrumental: false } });
  const song = rerecording(scoreTransfer(source)!, profile.selection);
  const view = mount({ selection: profile.selection });
  view.changeProps({ selection: profile.selection, reuse: { song, revision: 1 } });
  expect(await screen.findByText(/keine Umwandlung/)).toBeTruthy();
  expect(requests).toEqual([]);
  fireEvent.submit(document.getElementById("genForm")!);
  await waitFor(() => expect(requests[0]).toMatchObject({ title: "Harbour (YuE2 3B)", style: "folk", lyrics: "[Verse]\nWords", duration: 60, seed: -1,
    yue2: { abc: "X:1\nK:C\nCDEF|", cot: "full", source_song_id: "song" } }));

  fireEvent.change(screen.getByLabelText("Eigene ABC-Partitur"), { target: { value: "" } });
  expect(screen.queryByText(/keine Umwandlung/)).toBeNull();
  view.changeProps({ selection: profile.selection, reuse: { song, revision: 2 } });
  expect(await screen.findByText(/keine Umwandlung/)).toBeTruthy();
  const other = { ...source, id: "other", engine: "ace-step", params: { prompt: "Warm jazz", duration: 60 }, result_meta: null };
  view.changeProps({ selection: profile.selection, reuse: { song: other, revision: 3 } });
  await waitFor(() => expect(screen.queryByText(/keine Umwandlung/)).toBeNull());
});

it("retries the focus until a closed section opened and drops the score link with another song", async () => {
  const flash = catalogWithFlash(null).profiles![0];
  currentPolicy = { ...policy, available: true, capabilities: flash.capabilities };
  const song = flashSong({ lyrics: "[Verse]\nOld words", params: { model_selection: flash.selection, style: "folk", lyrics: "[Verse]\nOld words", instrumental: false, duration: 60 } });
  const view = mount();
  view.changeProps({ selection: flash.selection });
  const text = await screen.findByRole<HTMLTextAreaElement>("textbox", { name: "Lyrics", hidden: true });
  const closed = vi.spyOn(text, "focus").mockImplementationOnce(() => {});
  view.changeProps({ selection: flash.selection, reuse: { song: flashVersion(song, "lyrics", "de"), revision: 1, focus: "lyrics" } });
  await waitFor(() => expect(document.activeElement).toBe(text));
  expect(closed.mock.calls.length).toBeGreaterThan(1);
  expect(screen.getByText(/Es entsteht eine neue Aufnahme/)).toBeTruthy();

  const other = { ...song, id: "other", engine: "ace-step", params: { prompt: "Warm jazz", duration: 60 }, result_meta: null };
  view.changeProps({ selection: flash.selection, reuse: { song: other, revision: 2 } });
  await waitFor(() => expect(screen.queryByText(/Es entsteht eine neue Aufnahme/)).toBeNull());
});

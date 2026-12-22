// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { LANGS, setLang } from "../../i18n.js";
import { textBudgetTexts } from "../../text-budget-i18n";
import type { Generation, GenerationPolicy, CatalogProfile } from "../../types";
import { I18nProvider } from "../i18n";
import { catalogWithDiffRhythm2, catalogWithFlash, catalogWithHeartMuLa, catalogWithMimetic, catalogWithStableAudio } from "../models/model-fixtures";
import { GenerationAdmissionProvider } from "./admission";
import { GenerationForm } from "./GenerationForm";
import type { SongTextBudget, TextBudget } from "./text-budget";
import { TextMeter } from "./TextMeter";

const ipc = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: ipc.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const none: SongTextBudget = { text: null, text_from_plan: false, plan_caption: null, description: null, negative_prompt: null, description_tokens: null };
const flash = catalogWithFlash().profiles![0], heartmula = catalogWithHeartMuLa().profiles![0], stableAudio = catalogWithStableAudio().profiles![0];
const mimetic = catalogWithMimetic().profiles![0], diffrhythm = catalogWithDiffRhythm2().profiles![0];
const tokens = (used: number, limit: number): TextBudget => ({ used, limit, unit: "tokens" });
const characters = (used: number): TextBudget => ({ used, limit: 4096, unit: "characters" });
const bytes = (used: number): TextBudget => ({ used, limit: 8192, unit: "bytes" });
let answer: (request: Generation) => SongTextBudget | Promise<SongTextBudget>;

beforeEach(() => {
  setLang("de"); answer = () => none;
  ipc.invoke.mockReset().mockImplementation(async (command: string, args: { request: Generation; selection?: CatalogProfile["selection"] }) => {
    const profile = [flash, heartmula, stableAudio, mimetic, diffrhythm].find(({ selection }) => selection.synthesis === args?.selection?.synthesis);
    if (command === "generation_policy") return { backend: "gpu", cpu_iteration_behavior: "ask", available: true, capabilities: (profile ?? flash).capabilities } satisfies Partial<GenerationPolicy>;
    if (command === "get_generation_form_preferences") return { duration: 90, bpm: 0, inference_steps: 30, lm_temperature: 1.2, variants: 1 };
    if (command === "song_text_budget") return answer(args.request);
    if (command === "generate") return { ids: ["song-1"] };
    if (command === "queue") return { queued: 0, running: [], active: false, progress: null, library: { count: 0, bytes: 0 } };
  });
});
afterEach(cleanup);

function mount(profile: CatalogProfile) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const view = ({ selection }: CatalogProfile) => <QueryClientProvider client={client}><I18nProvider><GenerationAdmissionProvider>
    <GenerationForm selection={selection} settingsBlocked={false} />
  </GenerationAdmissionProvider></I18nProvider></QueryClientProvider>;
  const { rerender } = render(view(profile));
  return (next: CatalogProfile) => rerender(view(next));
}
const describe = (text: string) => fireEvent.change(document.querySelector("#generation-prompt")!, { target: { value: text } });
const sing = () => fireEvent.change(document.querySelector("[name=lyrics]")!, { target: { value: "La la" } });
const meters = () => [...document.querySelectorAll<HTMLElement>(".text-meter")];
const generate = () => document.querySelector<HTMLButtonElement>("#genBtn")!;

it("shows the backend's count at description and lyrics and connects it with the fields", async () => {
  answer = () => ({ ...none, text: characters(2856) });
  mount(flash);
  expect(await screen.findAllByText("Noch 1.240 von 4.096 Zeichen frei")).toHaveLength(2);
  for (const field of ["#generation-prompt", "#generation-style", "[name=lyrics]"]) {
    const ids = document.querySelector(field)!.getAttribute("aria-describedby")!.split(" ");
    expect(ids.some(id => document.getElementById(id)?.textContent?.includes("1.240"))).toBe(true);
  }
  expect(meters().map(meter => meter.dataset.level)).toEqual(["free", "free"]);
});

it("blocks a song whose texts are too long and keeps every letter", async () => {
  answer = ({ prompt }) => ({ ...none, text: characters(prompt!.length) });
  mount(flash); await screen.findAllByText(/frei$/); sing();
  describe("x".repeat(4096));
  expect(await screen.findAllByText("Noch 0 von 4.096 Zeichen frei")).toHaveLength(2);
  expect(generate().disabled).toBe(false);
  describe("x".repeat(4097));
  expect(await screen.findAllByText("1 über der Grenze von 4.096 Zeichen")).toHaveLength(2);
  expect(screen.getAllByText("Zu lang:")).toHaveLength(2);
  expect(screen.getByText(/zusammen zu lang für dieses Modell/)).toBeTruthy();
  expect(generate().disabled).toBe(true);
  expect(document.querySelector<HTMLTextAreaElement>("#generation-prompt")!.value).toHaveLength(4097);
});

it("drops the numbers of the previous model at once", async () => {
  let reply = (_: SongTextBudget) => {};
  answer = ({ model_selection }) => model_selection!.synthesis === flash.selection.synthesis
    ? { ...none, text: characters(5000) } : new Promise(resolve => { reply = resolve; });
  const change = mount(flash);
  await waitFor(() => expect(meters()).toHaveLength(2));
  change(heartmula);
  expect(meters()).toHaveLength(0);
  await waitFor(() => expect(ipc.invoke.mock.lastCall?.[1]?.request?.model_selection).toEqual(heartmula.selection));
  reply({ ...none, text: bytes(4096) });
  expect((await screen.findAllByText("50 % belegt")).length).toBeGreaterThan(0);
  expect(document.body.textContent).not.toContain("von 4.096 Zeichen");
});

it("shows nothing where no limit is known or the count fails", async () => {
  const change = mount(flash);
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("song_text_budget", expect.anything()));
  expect(meters()).toHaveLength(0);
  answer = () => { throw new Error("offline"); };
  change(heartmula); describe("Folk"); sing();
  await waitFor(() => expect(generate().disabled).toBe(false));
  expect(meters()).toHaveLength(0);
});

it("names a token limit without a share until the texts are really too long", async () => {
  const description_tokens = { limit: 256, cut: true };
  answer = ({ prompt }) => ({ ...none, text: bytes(prompt!.length), description_tokens });
  mount(stableAudio);
  expect(await screen.findByText(/höchstens 256 Token.*lässt es weg\. Automatisch ergänzte Angaben zählen mit\..*noch nicht zählen/)).toBeTruthy();
  expect(meters()).toHaveLength(0);
  describe("x".repeat(8193));
  expect(await screen.findByText("101 % belegt")).toBeTruthy();
  expect(generate().disabled).toBe(true);
});

it("shows the tokens at the description and the share of all texts at the lyrics", async () => {
  answer = () => ({ ...none, text: bytes(4096), description: tokens(412, 512) });
  mount(diffrhythm);
  const atDescription = await screen.findByText("Noch 100 von 512 Token frei");
  expect(meters().map(meter => meter.textContent)).toEqual([
    "Platz für Beschreibung und StilNoch 100 von 512 Token frei", expect.stringMatching(/^Platz für alle Texte50 % belegt/),
  ]);
  expect(atDescription.closest(".text-budget")).toBeTruthy();
  expect(document.querySelector(".lyrics-settings .text-meter")!.textContent).toContain("50 % belegt");
  const ids = document.querySelector("#generation-style")!.getAttribute("aria-describedby")!.split(" ");
  expect(ids.map(id => document.getElementById(id)?.textContent).join(" ")).toMatch(/Noch 100 von 512 Token.*Automatisch ergänzte Angaben zählen mit/);
  expect(screen.queryByText(/noch nicht zählen/)).toBeNull();
});

it("announces the share of all texts once, also while the lyrics are folded away", async () => {
  answer = ({ prompt }) => ({ ...none, text: bytes(prompt!.length), description: tokens(9, 512) });
  mount(diffrhythm);
  await screen.findByText("Noch 503 von 512 Token frei");
  const lyrics = document.querySelector<HTMLDetailsElement>(".lyrics-settings")!;
  const said = () => [...document.querySelectorAll("#genForm [role=status]")].map(status => status.textContent).filter(text => text?.startsWith("Platz"));
  expect(said()).toEqual([]);
  fireEvent.click(lyrics.querySelector("summary")!);
  await waitFor(() => expect(lyrics.open).toBe(false));
  expect(lyrics.querySelector("[role=status]")).toBeNull();
  for (const [length, text] of [[7500, "Platz für alle Texte: Fast voll"], [8193, "Platz für alle Texte: Zu lang"]] as const) {
    describe("x".repeat(length));
    await waitFor(() => expect(said()).toEqual([text]));
  }
});

it("counts tempo, bars and negative prompt of a clip and names the text that is too long", async () => {
  answer = ({ prompt, mimetic: options }) => ({ ...none, text: bytes(20), description: tokens(prompt!.length, 128), negative_prompt: options?.negative_prompt ? tokens(129, 128) : null });
  mount(mimetic);
  const latest = () => ipc.invoke.mock.calls.filter(([name]) => name === "song_text_budget").at(-1)![1].request as Generation;
  describe("x".repeat(128));
  expect(await screen.findByText("Noch 0 von 128 Token frei")).toBeTruthy();
  expect(latest()).toMatchObject({ bars: 1, bpm: 120, cfg_scale: 6 });
  expect(generate().disabled).toBe(false);
  fireEvent.change(document.querySelector("[name=negative_prompt]")!, { target: { value: "noise" } });
  expect(await screen.findByText("1 über der Grenze von 128 Token")).toBeTruthy();
  expect(screen.getByText("Der Negativprompt ist zu lang für dieses Modell. Kürze ihn.")).toBeTruthy();
  expect(screen.queryByText(/^Beschreibung und Stil sind zusammen/)).toBeNull();
  expect(generate().disabled).toBe(true);
  describe("x".repeat(129));
  expect(await screen.findByText("Beschreibung und Stil sind zusammen zu lang für dieses Modell. Kürze sie.")).toBeTruthy();
});

it("counts the very prompt that an empty description gets and rolls a new one for the next song", async () => {
  const lyrics = "x".repeat(4096);
  const used = (request: Generation) => request.prompt!.length + request.lyrics!.length;
  answer = request => ({ ...none, text: characters(used(request)) });
  mount(flash); await screen.findAllByText(/frei$/);
  const write = (text: string) => fireEvent.change(document.querySelector("[name=lyrics]")!, { target: { value: text } });
  describe(" ".repeat(8193)); write(lyrics);
  expect(await screen.findByText(/zusammen zu lang/)).toBeTruthy();
  expect(screen.getByText(/zufälligen Prompt ein. Er ist hier schon mitgezählt/)).toBeTruthy();
  expect(generate().disabled).toBe(true);

  const counted = () => ipc.invoke.mock.calls.filter(([name]) => name === "song_text_budget").at(-1)![1].request as Generation;
  const { prompt } = counted();
  expect(prompt!.trim()).not.toBe("");
  write(lyrics.slice(prompt!.length));
  expect(await screen.findAllByText(/Noch 0 von 4.096 Zeichen frei/)).toHaveLength(2);
  expect(generate().disabled).toBe(false);
  fireEvent.submit(document.querySelector("#genForm")!);
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("generate", expect.anything()));
  const sent = ipc.invoke.mock.calls.find(([name]) => name === "generate")![1].request as Generation;
  expect([sent.prompt, used(sent)]).toEqual([prompt, 4096]);
  expect(document.querySelector<HTMLTextAreaElement>("#generation-prompt")!.value).toBe(prompt);

  describe("");
  await waitFor(() => expect(counted().prompt).not.toBe(prompt));
  expect(counted().prompt!.trim()).not.toBe("");
});

it("names the plan description where it shares the room with the lyrics", async () => {
  answer = () => ({ ...none, text: characters(4097), text_from_plan: true });
  mount(flash);
  expect(await screen.findAllByText("Platz für Songplan-Beschreibung und Songtext")).toHaveLength(2);
  expect(screen.getByText(/^Songplan-Beschreibung und Songtext sind zusammen zu lang/)).toBeTruthy();
  expect(screen.queryByText(/^Beschreibung, Stil und Songtext/)).toBeNull();
  expect(screen.queryByText(/zufälligen Prompt ein/)).toBeNull();
});

it("checks the plan description on its own", async () => {
  answer = () => ({ ...none, text: characters(10), plan_caption: { used: 2049, limit: 2048, unit: "characters" } });
  mount(flash);
  expect(await screen.findByText("1 über der Grenze von 2.048 Zeichen")).toBeTruthy();
  expect(document.querySelector("#flash-plan-caption-budget")).toBeTruthy();
  expect(generate().disabled).toBe(true);
});

it("announces only the change to nearly full and too long", () => {
  const view = (used: number) => <I18nProvider><TextMeter label="Platz" budget={characters(used)} announce /></I18nProvider>;
  const { rerender } = render(view(3000)), said = () => screen.getByRole("status").textContent;
  expect(said()).toBe("");
  for (const [used, text] of [[3686, ""], [3687, "Platz: Fast voll"], [4096, "Platz: Fast voll"], [4097, "Platz: Zu lang"], [5000, "Platz: Zu lang"], [10, ""]] as const) {
    rerender(view(used));
    expect(said()).toBe(text);
  }
});

it("never rounds a share to the wrong side of the limit", () => {
  const view = (used: number) => <I18nProvider><TextMeter budget={bytes(used)} /></I18nProvider>;
  const { rerender } = render(view(8191));
  for (const [used, share] of [[8191, "99 % belegt"], [8192, "100 % belegt"], [8193, "101 % belegt"]] as const) {
    rerender(view(used));
    expect(screen.getByText(share)).toBeTruthy();
  }
});

it("has the texts in every language", () => {
  expect(Object.keys(textBudgetTexts).sort()).toEqual(Object.keys(LANGS).sort());
  for (const texts of Object.values(textBudgetTexts)) {
    for (const text of [texts.free("12", "34"), texts.excess("12", "34"), texts.tokens_free("12", "34"), texts.tokens_excess("12", "34")]) expect(text).toMatch(/12.*34|34.*12/);
    for (const text of [texts.tokens_cut("128"), texts.tokens_refused("128")]) expect(text).toContain("128");
  }
});

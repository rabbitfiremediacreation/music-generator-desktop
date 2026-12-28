// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../flash/test-support";
import { setLang } from "../i18n.js";
import { queryKeys } from "../react/data";
import type { Song } from "../types";
import { MasterDialog } from "./MasterDialog";
import { playsMaster, songVersions } from "./playback";
import { canMaster } from "./song";
import { defaultMasterOptions, type MasterOptions, type SongMaster } from "./types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (...call: unknown[]) => call[0] === "master_curves" ? [] : mocks.invoke(...call), convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));

const song = (patch: Partial<Song> = {}) => flashSong({ lyrics: "[Verse]\nText", params: {}, ...patch });
const master = (patch: Partial<SongMaster> = {}, options: MasterOptions = defaultMasterOptions): SongMaster => ({
  id: "master", options, status: "done", error: null, finished_at: "2026-12-20T10:00:00Z",
  result: { options, way: "tracks", loudness_before: -18, loudness_after: -14 }, ...patch,
});
const withModel = (status: string) => mocks.invoke.mockImplementation(async (command: string) =>
  command === "stem_models" ? { models: [{ id: "htdemucs", status }] } : song());
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args);
const open = async (shown: Song, onModels = vi.fn()) => {
  const view = renderFlash(<MasterDialog song={shown} onClose={vi.fn()} onModels={onModels} />);
  await screen.findByRole("radio", { name: "Getrennte Spuren" });
  return view;
};
const announced = () => screen.getAllByRole("status").map(status => status.textContent);
const radio = (name: string) => screen.getByRole<HTMLInputElement>("radio", { name });

beforeEach(() => { setLang("de"); mocks.invoke.mockReset(); withModel("ready"); });
afterEach(cleanup);

it("masters with the chosen preset, filter and mix of the separated tracks", async () => {
  await open(song());
  expect(radio("Ausgewogen").checked && radio("Sanft").checked && radio("Getrennte Spuren").checked).toBe(true);
  fireEvent.click(radio("Warm"));
  fireEvent.click(radio("Stark"));
  fireEvent.click(radio("Soft-Clip"));
  expect(screen.getByText(/Rundet kurze Spitzen ab/)).toBeTruthy();
  expect(radio("Preset").checked).toBe(true);
  fireEvent.click(radio("Laut −9 LUFS"));
  expect(screen.getByText(/Zielt auf diesen Wert, auf ±0,5 LU genau/)).toBeTruthy();
  expect(screen.getByText(/bestimmt der Maximizer nur, wie die Spitzen/)).toBeTruthy();
  expect(screen.queryByText(/Rundet kurze Spitzen ab/)).toBeNull();
  expect(screen.queryByText(/Richtwert der App für Apple/)).toBeNull();
  fireEvent.click(radio("Apple Music −16 LUFS"));
  expect(screen.getByText(/Richtwert der App für Apple Music/)).toBeTruthy();
  fireEvent.click(radio("Laut −9 LUFS"));
  const vocals = screen.getByRole<HTMLInputElement>("slider", { name: /Gesang/ });
  fireEvent.change(vocals, { target: { value: "1.5" } });
  expect(vocals.getAttribute("aria-valuetext")).toBe("+1,5 dB");
  fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
  await waitFor(() => expect(calls("master_song")).toEqual([
    { id: "song", options: { preset: "warm", style_amount: 50, low_end: 50, spectral: "strong", maximizer: "clip", loudness: "loud", tiktok: "off", tracks: true, mix: { vocals: 1.5, drums: 0, bass: 0, other: 0 } } },
  ]));
});

it("works on the stereo mix when the listener prefers it", async () => {
  await open(song());
  fireEvent.click(radio("Stereosumme"));
  const mix = screen.getByRole<HTMLFieldSetElement>("group", { name: "Mix anpassen" });
  expect(mix.disabled).toBe(true);
  expect(within(mix).getByRole<HTMLInputElement>("slider", { name: /Gesang/ }).disabled).toBe(true);
  fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
  await waitFor(() => expect(calls("master_song")[0]).toMatchObject({ options: { tracks: false } }));
});

it("follows the detected style until the listener picks another one", async () => {
  mocks.invoke.mockImplementation(async (command: string) =>
    command === "stem_models" ? { models: [{ id: "htdemucs", status: "ready" }] } : command === "master_style" ? "hip_hop" : song());
  await open(song());
  expect((await screen.findByRole<HTMLOptionElement>("option", { name: "Automatisch (Hip-Hop)" })).selected).toBe(true);
  expect(calls("master_style")).toEqual([{ id: "song" }]);
  fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
  await waitFor(() => expect(calls("master_song")[0]).not.toHaveProperty("options.style"));
  fireEvent.change(screen.getByRole("listbox", { name: "Stilrichtung" }), { target: { value: "acoustic" } });
  fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
  await waitFor(() => expect(calls("master_song")[1]).toMatchObject({ options: { style: "acoustic" } }));
  fireEvent.change(screen.getByRole("listbox", { name: "Stilrichtung" }), { target: { value: "automatic" } });
  fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
  await waitFor(() => expect(calls("master_song")[2]).toMatchObject({ options: { style: null } }));
});

it("lets the listener set how strongly the style reaches beyond the preset", async () => {
  mocks.invoke.mockImplementation(async (command: string) =>
    command === "stem_models" ? { models: [{ id: "htdemucs", status: "ready" }] } : command === "master_style" ? "rock" : song());
  await open(song());
  const strength = await screen.findByRole<HTMLInputElement>("slider", { name: "Stilstärke" });
  await waitFor(() => expect(strength.disabled).toBe(false));
  expect(strength.getAttribute("aria-valuetext")).toBe("50\u00a0%");
  expect(strength.step).toBe("1");
  fireEvent.change(strength, { target: { value: "55" } });
  expect(strength.getAttribute("aria-valuetext")).toBe("55\u00a0%");
  fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
  await waitFor(() => expect(calls("master_song")[0]).toMatchObject({ options: { style_amount: 55 } }));
  fireEvent.change(screen.getByRole("listbox", { name: "Stilrichtung" }), { target: { value: "neutral" } });
  expect(strength.disabled).toBe(true);
});

it("controls the low end by half unless the listener or an older master says otherwise", async () => {
  await open(song());
  const control = screen.getByRole<HTMLInputElement>("slider", { name: "Tiefbass-Kontrolle" });
  expect(control.getAttribute("aria-valuetext")).toBe("50\u00a0%");
  fireEvent.change(control, { target: { value: "0" } });
  fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
  await waitFor(() => expect(calls("master_song")[0]).toMatchObject({ options: { low_end: 0 } }));
});

it("shows the low-end control as off for a master from before it existed", async () => {
  const { low_end: _, ...options } = defaultMasterOptions;
  await open(song({ master: master({}, options) }));
  expect(screen.getByRole<HTMLInputElement>("slider", { name: "Tiefbass-Kontrolle" }).value).toBe("0");
});

it("proposes a fade-out for a song that breaks off and never turns it on by itself", async () => {
  mocks.invoke.mockImplementation(async (command: string) =>
    command === "stem_models" ? { models: [{ id: "htdemucs", status: "ready" }] } : command === "propose_fade_out" ? 4.5 : song());
  await open(song());
  const proposal = await screen.findByRole("button", { name: /^Fade-out: 4,5/ });
  fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
  await waitFor(() => expect(calls("master_song").at(-1)?.options.fade_out).toBeUndefined());
  fireEvent.click(proposal);
  const slider = screen.getByRole<HTMLInputElement>("slider", { name: "Fade-out" });
  expect(slider.value).toBe("4.5");
  expect(screen.queryByText("Der Song bricht am Ende ab.")).toBeNull();
  for (const [value, fade_out] of [["12", 12], ["0", undefined]] as const) {
    fireEvent.change(slider, { target: { value } });
    fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
    await waitFor(() => expect(calls("master_song").at(-1)?.options.fade_out).toBe(fade_out));
  }
});

it("leaves a song with a quiet ending without a hint and names the fade-out of the last master", async () => {
  mocks.invoke.mockImplementation(async (command: string) =>
    command === "stem_models" ? { models: [{ id: "htdemucs", status: "ready" }] } : command === "propose_fade_out" ? null : song());
  await open(song({ master: master({}, { ...defaultMasterOptions, fade_out: 6 }) }));
  await waitFor(() => expect(calls("propose_fade_out")).toHaveLength(1));
  expect(screen.getByText(/ · Fade-out: 6/)).toBeTruthy();
  fireEvent.change(screen.getByRole("slider", { name: "Fade-out" }), { target: { value: "0" } });
  expect(screen.queryByText("Der Song bricht am Ende ab.")).toBeNull();
});

it("shows the exciter outside the advanced settings and keeps it off until someone raises it", async () => {
  await open(song());
  const strength = screen.getByRole<HTMLInputElement>("slider", { name: "Exciter" });
  expect(strength.closest("details")).toBeNull();
  expect(strength.getAttribute("aria-valuetext")).toBe("Aus");
  for (const [value, exciter] of [["50", 50], ["0", undefined]] as const) {
    fireEvent.change(strength, { target: { value } });
    fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
    await waitFor(() => expect(calls("master_song").at(-1)?.options.exciter).toBe(exciter));
  }
});

it("shows the exciter of the last master and leaves the advanced settings closed", async () => {
  await open(song({ master: master({}, { ...defaultMasterOptions, exciter: 40 }) }));
  expect(screen.getByRole("slider", { name: "Exciter" }).getAttribute("aria-valuetext")).toBe("40\u00a0%");
  expect(document.querySelector<HTMLDetailsElement>(".master-advanced")?.open).toBe(false);
});

it("leaves the hits of the song neutral until someone shapes them", async () => {
  await open(song());
  const hits = within(screen.getByRole("group", { name: /^Transienten/ }));
  const [attack, sustain] = ["Anschlag", "Ausklang"].map(name => hits.getByRole<HTMLInputElement>("slider", { name }));
  expect([attack, sustain].map(slider => slider.getAttribute("aria-valuetext"))).toEqual(["0 dB", "0 dB"]);
  expect(attack.closest("details")?.open).toBe(false);
  for (const [slider, value, transients] of [
    [attack, "4", { attack: 4, sustain: 0 }], [sustain, "-1", { attack: 4, sustain: -1 }],
    [attack, "0", { attack: 0, sustain: -1 }], [sustain, "0", undefined],
  ] as const) {
    fireEvent.change(slider, { target: { value } });
    fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
    await waitFor(() => expect(calls("master_song").at(-1)?.options.transients).toEqual(transients));
  }
});

it("opens the advanced settings with the shaped hits of the last master", async () => {
  await open(song({ master: master({}, { ...defaultMasterOptions, transients: { attack: 3.5, sustain: -1 } }) }));
  const attack = within(screen.getByRole("group", { name: /^Transienten/ })).getByRole<HTMLInputElement>("slider", { name: "Anschlag" });
  expect(attack.getAttribute("aria-valuetext")).toBe("+3,5 dB");
  expect(attack.closest("details")?.open).toBe(true);
});

const optimization = () => screen.getByRole<HTMLInputElement>("switch", { name: "TikTok-Optimierung" });
const started = async () => {
  fireEvent.click(screen.getByRole("button", { name: /^(Mastern|Neu mastern)$/ }));
  await waitFor(() => expect(calls("master_song")).toHaveLength(1));
  return calls("master_song")[0].options;
};

it("optimizes for TikTok only on request, with highs in mono and the loudness of streaming", async () => {
  await open(song());
  expect(optimization().checked).toBe(false);
  expect(radio("Höhen in Mono").closest("fieldset")?.disabled).toBe(true);
  expect(screen.getByText(/keine Vorgabe von TikTok/)).toBeTruthy();
  fireEvent.click(radio("Laut −9 LUFS"));
  fireEvent.click(optimization());
  expect(radio("Höhen in Mono").closest("fieldset")?.disabled).toBe(false);
  expect(radio("Höhen in Mono").checked && radio("Streaming −14 LUFS").checked).toBe(true);
  expect(await started()).toMatchObject({ tiktok: "mono_highs", loudness: "streaming" });
});

it("leaves the level and the loudness of the TikTok optimization to the listener", async () => {
  await open(song());
  fireEvent.click(optimization());
  fireEvent.click(radio("Apple Music −16 LUFS"));
  fireEvent.click(radio("Ganz mono"));
  expect(radio("Apple Music −16 LUFS").checked).toBe(true);
  expect(await started()).toMatchObject({ tiktok: "mono", loudness: "apple" });
});

it("keeps the chosen loudness when the TikTok optimization is turned off again", async () => {
  const options: MasterOptions = { ...defaultMasterOptions, tiktok: "full_stereo", loudness: "loud" };
  await open(song({ master: master({}, options) }));
  expect(radio("Volles Stereo").checked).toBe(true);
  expect(screen.getByText(/TikTok-Optimierung: Volles Stereo/)).toBeTruthy();
  fireEvent.click(optimization());
  expect(await started()).toMatchObject({ tiktok: "off", loudness: "loud" });
});

it("shows the TikTok optimization as off for a master from before it existed", async () => {
  const { tiktok: _, ...options } = defaultMasterOptions;
  await open(song({ master: master({}, options) }));
  expect(optimization().checked).toBe(false);
  expect(screen.queryByText(/TikTok-Optimierung:/)).toBeNull();
});

it("explains a missing separation model and leads to the models", async () => {
  withModel("missing");
  const onModels = vi.fn();
  await open(song(), onModels);
  expect(radio("Getrennte Spuren").disabled && radio("Stereosumme").checked).toBe(true);
  expect(screen.getByText(/fehlt das Trennmodell HTDemucs/)).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Trennmodelle verwalten" }));
  expect(onModels).toHaveBeenCalledOnce();
});

it("masters with tracks the song already has, without a separation model", async () => {
  mocks.invoke.mockImplementation(async (command: string) =>
    command === "stem_models" ? { models: [{ id: "htdemucs", status: "engine_missing_status" }] } : command === "has_master_tracks" ? true : song());
  await open(song());
  expect(calls("has_master_tracks")).toEqual([{ id: "song" }]);
  expect(radio("Getrennte Spuren").checked).toBe(true);
  expect(screen.queryByText(/fehlt das Trennmodell HTDemucs/)).toBeNull();
  expect(await started()).toMatchObject({ tracks: true });
});

it("still masters in stereo while the tracks are unknown because the lookup failed", async () => {
  mocks.invoke.mockImplementation(async (command: string) => {
    if (command === "has_master_tracks") throw "audio_conversion_failed";
    return command === "stem_models" ? { models: [{ id: "htdemucs", status: "engine_missing_status" }] } : song();
  });
  await open(song());
  expect(radio("Getrennte Spuren").disabled && radio("Stereosumme").checked).toBe(true);
  expect(await started()).toMatchObject({ tracks: false });
});

it("tells why separated tracks were asked for but not used", async () => {
  const result = { options: defaultMasterOptions, way: "fallback" as const, loudness_before: -18, loudness_after: -14, fallback: "stem_engine_missing" };
  await open(song({ master: master({ result }) }));
  expect(screen.getByText(/In Stereo gemastert, weil die Trennung fehlschlug/)).toBeTruthy();
  expect(screen.getByText(/^⚠ Installiere die Laufzeit für Quelltrennung/)).toBeTruthy();
});

it.each([
  ["stem_engine_missing", /Installiere die Laufzeit für Quelltrennung/],
  ["stem_model_missing", /Installiere die angeforderte Modellrevision/],
  ["master_running", /Dieser Song wird gerade gemastert/],
])("explains %s when the start was refused while the dialog was open", async (code, text) => {
  mocks.invoke.mockImplementation(async (command: string) => {
    if (command === "master_song") throw code;
    return { models: [{ id: "htdemucs", status: "ready" }] };
  });
  await open(song());
  fireEvent.click(screen.getByRole("button", { name: "Mastern" }));
  expect((await screen.findByRole("alert")).textContent).toMatch(text);
});

it("offers no vocals for an instrumental", async () => {
  await open(song({ lyrics: "[Instrumental]" }));
  expect(within(screen.getByRole("group", { name: "Mix anpassen" })).getAllByRole("slider").length).toBe(3);
});

it("opens an existing master with its values and offers removal in the footer", async () => {
  const options: MasterOptions = { preset: "clear", spectral: "off", maximizer: "bands", loudness: "apple", tracks: false, mix: defaultMasterOptions.mix };
  await open(song({ master_active: true, master: master({}, options) }));
  expect(radio("Klar").checked && radio("Mehrband").checked && radio("Apple Music −16 LUFS").checked).toBe(true);
  expect(radio("Stereosumme").checked).toBe(true);
  expect(screen.getByRole("button", { name: "Neu mastern" })).toBeTruthy();
  expect(screen.getByText(/Maximizer: Mehrband · Lautheit: Apple Music −16 LUFS/)).toBeTruthy();
  const remove = screen.getByRole("button", { name: "Master entfernen" });
  expect(remove.closest("footer")).toBeTruthy();
  fireEvent.click(remove);
  await waitFor(() => expect(calls("remove_master")).toEqual([{ id: "song", master: "master" }]));
});

it.each([
  [{ reach: "reached", audible: false }, []],
  [{ reach: "reached", audible: true }, [/hörbar verzerren oder pumpen/]],
  [{ reach: "missed", audible: false }, [/^⚠ Das Lautheitsziel wurde nicht erreicht\.$/]],
  [{ reach: "capped", audible: true }, [/über 12 dB/, /hörbar verzerren oder pumpen/]],
] as const)("reports peak and limiting of a loud master and warns about %o", async (verdict, warnings) => {
  const options: MasterOptions = { ...defaultMasterOptions, maximizer: "clip", loudness: "loud" };
  const result = { options, way: "stereo" as const, loudness_before: -13.8, loudness_after: -9, true_peak: -2.3, limiting: 9.4, deepest: 16, ...verdict };
  await open(song({ master_active: true, master: master({ result }, options) }));
  expect(screen.getByText(/-13,8 → -9,0 LUFS · -2,3 dBTP · Begrenzung ≈ 9,4 dB, einzelne Spitzen ≈ 16,0 dB/)).toBeTruthy();
  const shown = screen.queryAllByText(/^⚠/).map(warning => warning.textContent);
  expect(shown).toHaveLength(warnings.length);
  warnings.forEach((warning, index) => expect(shown[index]).toMatch(warning));
});

it("shows the running step, cancels it and explains a failure", async () => {
  const view = await open(song({ master: master({ status: "separating", result: null }) }));
  expect(announced()).toContain("Spuren werden getrennt");
  expect(screen.getByRole("progressbar").hasAttribute("value")).toBe(false);
  expect(radio("Warm").closest("fieldset")!.disabled).toBe(true);
  fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
  await waitFor(() => expect(calls("cancel_master")).toEqual([{ id: "master" }]));
  view.update(<MasterDialog song={song({ master: master({ status: "error", error: "master_format", result: null }) })} onClose={vi.fn()} />);
  expect(screen.getByRole("alert").textContent).toMatch(/bleibt, wie er war.*lässt sich nicht mastern/);
});

it("shows how far the rendering is and announces only the step", async () => {
  const running = song({ master: master({ status: "rendering", result: null }) });
  const { client } = await open(running);
  act(() => { client.setQueryData(queryKeys.progress, { master: { job_id: "master", overall_percent: 72 } }); });
  await waitFor(() => expect(screen.getByRole("progressbar").getAttribute("value")).toBe("72"));
  expect(announced()).toContain("Master wird gerechnet");
});

it("plays the master only when there is one and matches the louder version", () => {
  expect(playsMaster(song({ master_active: true }))).toBe(false);
  const mastered = song({ master_active: true, master: master() });
  expect(playsMaster(mastered)).toBe(true);
  expect(songVersions(mastered).map(version => version.master)).toEqual([true, false]);
  expect(songVersions(mastered)[0].level).toBeCloseTo(10 ** (-4 / 20));
  expect(songVersions({ ...mastered, master_active: false })[0].level).toBe(1);
  expect(songVersions(song())).toMatchObject([{ master: false, level: 1 }]);
});

it("offers mastering for every finished recording", () => {
  expect(canMaster(song({ engine: "minimax" }))).toBe(true);
  for (const patch of [{ status: "running" }, { output_kind: "midi" }, { audio_missing: true }] as const) expect(canMaster(song(patch))).toBe(false);
});

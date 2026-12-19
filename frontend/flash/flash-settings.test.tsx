// @vitest-environment happy-dom
import { useState } from "react";
import { cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import type { Rendition } from "../types";
import { FlashFields } from "./FlashFields";
import { FlashRendering } from "./FlashRendering";
import { FlashRerenderMenu } from "./FlashRerenderMenu";
import { flashRequest } from "./options";
import { flashSong, renderFlash } from "./test-support";
import type { FlashOptions } from "./types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
beforeEach(() => { setLang("de"); mocks.invoke.mockReset().mockResolvedValue(undefined); });
afterEach(cleanup);

/** Render the fields like the form does and return the options they lead to. */
function fields(initial: FlashOptions = {}) {
  let current = initial;
  function Form() {
    const [options, setOptions] = useState(initial);
    current = options;
    return <FlashFields options={options} onChange={setOptions} instrumental={false} />;
  }
  renderFlash(<Form />);
  return () => JSON.parse(JSON.stringify(current)) as FlashOptions;
}
const slide = (name: string, value: number) => fireEvent.change(screen.getByRole("slider", { name, hidden: true }), { target: { value: String(value) } });
const choose = (name: string, value: string) => fireEvent.change(screen.getByRole("combobox", { name, hidden: true }), { target: { value } });
const toggle = (name: string) => fireEvent.click(screen.getByRole("switch", { name, hidden: true }));

it("offers the octave of the vocals only with a score and forgets it with the score", () => {
  const options = fields({ score: "K:C\nC|" });
  slide("Oktave des Gesangs", -1);
  expect(options()).toEqual({ score: "K:C\nC|", score_octaves: -1 });
  fireEvent.click(screen.getByRole("button", { name: "Partitur entfernen", hidden: true }));
  expect(options()).toEqual({});
  expect(screen.queryByRole("slider", { name: "Oktave des Gesangs", hidden: true })).toBeNull();
});

it("moves all temperatures with one control and keeps single values", () => {
  const options = fields();
  slide("Kreativität", 2);
  expect(options()).toEqual({ sampling: { plan: { temperature: 1.2 }, abc: { temperature: 0.84 }, music: { temperature: 1.2 } } });
  slide("Kreativität", 0);
  expect(options()).toEqual({});
  fireEvent.change(screen.getAllByRole("slider", { name: "Temperatur", hidden: true })[1], { target: { value: "0.5" } });
  expect(options()).toEqual({ sampling: { abc: { temperature: 0.5 } } });
  expect(screen.getByText(/Temperaturen sind einzeln eingestellt/)).toBeTruthy();
});

it("offers to follow only a description that was given", () => {
  const options = fields();
  const label = "Nach dem Plan nur dieser Beschreibung folgen";
  expect(screen.queryByRole("switch", { name: label, hidden: true })).toBeNull();
  fireEvent.change(screen.getByRole("textbox", { name: "Eigene Beschreibung für den Songplan", hidden: true }), { target: { value: "warm jazz" } });
  toggle(label);
  expect(options()).toEqual({ plan_caption: "warm jazz", plan_caption_prompt: true });
});

it("stores a method, an overlap and one piece only where they differ from the default", () => {
  const options = fields();
  choose("Verfahren", "ab3");
  choose("Überlappung der Abschnitte", "32");
  expect(options()).toEqual({ sampler: "ab3", redo: 32 });
  toggle("Song am Stück rendern");
  expect(options().streaming).toBe(false);
  expect(screen.queryByRole("combobox", { name: "Überlappung der Abschnitte", hidden: true })).toBeNull();
  toggle("Song am Stück rendern");
  choose("Überlappung der Abschnitte", "16");
  choose("Verfahren", "midpoint");
  expect(options()).toEqual({});
});

it("renders a song again with the steps of its own method", async () => {
  const song = flashSong({ params: { ...flashSong().params, inference_steps: 32, flash: { sampler: "euler" } } });
  renderFlash(<FlashRerenderMenu song={song} onError={vi.fn()} />);
  fireEvent.click(screen.getByRole("button", { name: "In anderer Qualität neu rechnen" }));
  expect(screen.getAllByRole("menuitem").map(item => item.textContent)).toEqual(["Hoch48 Iterationen", "Extra hoch64 Iterationen", "Ultra100 Iterationen"]);
  fireEvent.click(screen.getByRole("menuitem", { name: /Extra hoch/ }));
  await vi.waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("flash_rerender", { id: "song", steps: 64 }));
  cleanup();
  const rendition: Rendition = { id: "r", steps: 48, status: "running", sampler: "euler" };
  renderFlash(<FlashRendering rendition={rendition} />);
  expect(screen.getByRole("progressbar", { name: "„Hoch“ wird berechnet" })).toBeTruthy();
});

it("leaves unedited Flash options unset when the user explores the groups", () => {
  const options = fields();
  for (const summary of document.querySelectorAll("summary")) {
    fireEvent.click(summary);
    fireEvent.click(summary);
  }
  expect(options()).toEqual({});
  expect(flashRequest(options(), false)).toBeUndefined();
  expect(screen.queryByRole("slider", { name: "Oktave des Gesangs", hidden: true })).toBeNull();
});

it("drops the octave and original when the score is emptied by hand", () => {
  const options = fields({ score: "K:C\nC|", source_song_id: "original" });
  slide("Oktave des Gesangs", 2);
  expect(flashRequest(options(), false)).toMatchObject({ score_octaves: 2, source_song_id: "original" });
  const field = document.querySelector("textarea[name=flash_score]")!;
  fireEvent.change(field, { target: { value: "  " } });
  expect(screen.queryByRole("slider", { name: "Oktave des Gesangs", hidden: true })).toBeNull();
  expect(flashRequest(options(), false)).toBeUndefined();
  expect(field.closest("details")?.open).toBe(true);
  fireEvent.change(field, { target: { value: "K:C\nD|" } });
  expect(flashRequest(options(), false)).toEqual({ score: "K:C\nD|" });
});

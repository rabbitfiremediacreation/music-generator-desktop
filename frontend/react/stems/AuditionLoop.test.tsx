// @vitest-environment happy-dom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { setLang, t } from "../../i18n.js";
import { mockAudioContext, pairedFrames } from "./audio-context-mock";
import { AuditionLoop } from "./AuditionLoop";

afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

it("reloads changed audio while playing and continues at the same loop position", async () => {
  setLang("en");
  const audio = mockAudioContext();
  const first = vi.fn().mockResolvedValue(pairedFrames(4410));
  const view = render(<AuditionLoop rate={44100} load={first} />);
  fireEvent.click(screen.getByRole("button", { name: t("stem_spectral_audition") }));
  await screen.findByRole("button", { name: t("stem_spectral_audition_stop") });
  fireEvent.click(screen.getByRole("button", { name: t("stem_spectral_after") }));

  audio.clock.now = 1.02 + .25;
  const second = vi.fn().mockResolvedValue(pairedFrames(4410));
  view.rerender(<AuditionLoop rate={44100} load={second} />);
  await act(async () => {});

  expect(first).toHaveBeenCalledTimes(1);
  expect(second).toHaveBeenCalledTimes(1);
  expect(audio.sources.slice(0, 2).every(node => node.stop.mock.calls.length === 1)).toBe(true);
  const restarted = audio.sources.slice(2);
  expect(restarted).toHaveLength(2);
  for (const node of restarted) {
    const [when, offset] = node.start.mock.calls[0];
    expect(when).toBeCloseTo(1.29);
    expect(offset).toBeCloseTo(.07);
  }
  expect(audio.gains.slice(2).map(node => node.gain.value)).toEqual([0, 1]);
  expect(screen.getByRole("button", { name: t("stem_spectral_audition_stop") })).toBeTruthy();
});

it("waits for audio before it can play", () => {
  setLang("en");
  render(<AuditionLoop rate={44100} />);
  expect(screen.getByRole("button", { name: t("stem_spectral_audition") }).hasAttribute("disabled")).toBe(true);
});

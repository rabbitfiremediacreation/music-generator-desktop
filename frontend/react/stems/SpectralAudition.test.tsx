// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { setLang, t } from "../../i18n.js";
import { mockAudioContext, pairedFrames } from "./audio-context-mock";
import { SpectralAudition } from "./SpectralAudition";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke, convertFileSrc: vi.fn() }));
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

it("switches between sample-aligned stereo loops without restarting or applying the repair", async () => {
  setLang("en");
  const selection = { first: 20, end: 50, low_hz: 2500, high_hz: 2700, reduction_db: 9 };
  const middleFrame = [.25, -.25, .125, -.125];
  invoke.mockReset().mockResolvedValue(Array.from(new Uint8Array(pairedFrames(5, (frame, channel) => frame === 2 ? middleFrame[channel] : 0))));
  const { sources, gains, buffers, close } = mockAudioContext();

  const view = render(<SpectralAudition id="project" role="vocals" rate={44100} selection={selection} />);
  fireEvent.click(screen.getByRole("button", { name: t("stem_spectral_audition") }));
  const stop = await screen.findByRole("button", { name: t("stem_spectral_audition_stop") });
  expect(invoke).toHaveBeenCalledExactlyOnceWith("stem_spectral_audition", { id: "project", role: "vocals", selection });
  expect(buffers.flatMap(channels => channels.map(channel => channel[2]))).toEqual(middleFrame);
  expect(sources.map(node => node.start.mock.calls)).toEqual([[[1.02]], [[1.02]]]);
  expect(gains.map(node => node.gain.value)).toEqual([1, 0]);

  fireEvent.click(screen.getByRole("button", { name: t("stem_spectral_after") }));
  expect(gains.map(node => node.gain.setTargetAtTime.mock.calls)).toEqual([[[0, 1, .004]], [[1, 1, .004]]]);
  expect(sources.every(node => node.start.mock.calls.length === 1 && node.stop.mock.calls.length === 0)).toBe(true);
  fireEvent.click(stop);
  expect(sources.every(node => node.stop.mock.calls.length === 1)).toBe(true);
  view.unmount();
  expect(close).toHaveBeenCalledTimes(1);
});

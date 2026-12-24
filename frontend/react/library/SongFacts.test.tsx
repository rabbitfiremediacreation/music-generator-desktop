// @vitest-environment happy-dom
import { cleanup, render } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import type { Song } from "../../types";
import { I18nProvider } from "../i18n";
import { SongFacts } from "./SongFacts";

afterEach(cleanup);

function facts(result_meta: Record<string, unknown>) {
  const song = {
    id: "song", status: "done", engine: "ace-music-flash", result_meta,
    params: { model_selection: { provider: "ace-music-flash", synthesis: "ace-music-flash-acemusic-cpp-Q8_0", language: "" } },
  } as unknown as Song;
  render(<I18nProvider><SongFacts song={song} /></I18nProvider>);
  return [...document.querySelectorAll(".song-fact-line span")].map(fact => fact.textContent);
}

it("names engine, commit, quantization and Low VRAM of a Labs song", () => {
  const shown = facts({ runtime: "acemusic.cpp", runtime_revision: "33b15b042f7fd0e47765f991e8817ac7d153216d", quantization: "Q8_0", low_vram: true });
  expect(shown).toEqual(["acemusic.cpp 33b15b04", "Q8_0", "Low VRAM"]);
});

it("names the language model that a song of the Vulkan engine used", () => {
  const shown = facts({ runtime: "one-ace-flash", runtime_revision: "9ef27d441c26cba6f3835e082f81eb74b80268f1", language_model: "lm-int4" });
  expect(shown).toEqual(expect.arrayContaining(["one-ace-flash 9ef27d44", expect.stringMatching(/ lm-int4$/)]));
  cleanup();
  const older = facts({ runtime: "one-ace-flash", runtime_revision: "e7c507fe401262098e96adc219d119c42837139f" });
  expect(older).toEqual(["one-ace-flash e7c507fe"]);
});

it("mentions Low VRAM only if it was on", () => {
  expect(facts({ runtime: "acemusic.cpp", quantization: "BF16", low_vram: false })).not.toContain("Low VRAM");
});

it("names the DiT precision and Low VRAM of a native MLX song once", () => {
  const shown = facts({ runtime: "flash-mlx", flash: { dit_precision: "8-bit", low_vram: true } });
  expect(shown).toEqual(["flash-mlx", "DiT precision 8-bit", "Low VRAM"]);
});

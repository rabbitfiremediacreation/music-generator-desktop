// @vitest-environment happy-dom
import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, expect, it } from "vitest";
import { backend } from "./backend";
import { installBrowserPreview } from "./browser-preview";
import { flashApi } from "./flash/api";
import { flashResult } from "./flash/profile";

beforeEach(installBrowserPreview);
afterEach(clearMocks);

it("keeps Flash unlicensed in the preview even after model selection", async () => {
  const song = await backend.song("demo-vocals");
  await backend.selectModels(song.params.model_selection!);
  expect(await flashApi.terms()).toMatchObject({ accepted: false, record: null });
  await expect(flashApi.acceptTerms("preview")).rejects.toThrow("flash_consent_required");
  await expect(backend.generate(song.params)).rejects.toThrow("flash_consent_required");
  expect(await flashApi.terms()).toMatchObject({ accepted: false, record: null });
});

it("previews the available Flash actions without writing a song", async () => {
  expect((await backend.songs({ q: "Demo ·" })).length).toBe(6);
  expect(flashResult(await backend.song("demo-vocals"))?.score).toContain("V: Vocal");
  expect(flashResult(await backend.song("demo-instrumental"))?.score).not.toContain("V: Vocal");
  expect(await flashApi.extendable("demo-official")).toBe(false);
  expect(await flashApi.extendable("demo-draft")).toBe(false);
  expect(await flashApi.extendable("demo-vocals")).toBe(true);
  expect((await backend.song("demo-extended")).params.flash?.retake).toMatchObject({ song_id: "demo-vocals", extend: true });
  await flashApi.selectQuality("demo-vocals", 8);
  expect((await backend.song("demo-vocals")).params.inference_steps).toBe(8);
  const { running, progress } = await backend.queue();
  expect(progress).toMatchObject({ job_id: running[0].id, overall_percent: 42 });
  expect(await flashApi.cancelRerender(running[0].id)).toBe(true);
  expect((await backend.queue()).progress).toBeNull();
});

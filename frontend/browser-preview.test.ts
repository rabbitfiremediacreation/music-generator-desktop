// @vitest-environment happy-dom
import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { backend } from "./backend";
import { installBrowserPreview } from "./browser-preview";
import { flashApi } from "./flash/api";
import { flashResult } from "./flash/profile";
import { creativityOf } from "./flash/sampling";
import { flashVersion } from "./flash/versions";
import { defaultMasterOptions } from "./mastering/types";
import { trainingApi } from "./training/api";
import { jobsApi } from "./training/jobs/api";

beforeEach(installBrowserPreview);
afterEach(() => { clearMocks(); vi.unstubAllGlobals(); });

it("keeps Flash unlicensed in the preview even after model selection", async () => {
  const song = await backend.song("demo-vocals");
  await backend.selectModels(song.params.model_selection!);
  expect(await flashApi.terms()).toMatchObject({ accepted: false, record: null });
  await expect(flashApi.acceptTerms("preview")).rejects.toThrow("flash_consent_required");
  await expect(backend.generate(song.params)).rejects.toThrow("flash_consent_required");
  expect(await flashApi.terms()).toMatchObject({ accepted: false, record: null });
});

it("restores the demo LoRA, score and creativity for new lyrics", async () => {
  const song = await backend.song("demo-vocals");
  const { params } = flashVersion(song, "lyrics", "de");
  const adapter = (await backend.modelCatalog()).loras?.find(item => item.id === params.lora?.id);
  expect(adapter).toMatchObject({ base: "ace-music-flash", verified: true, source: { local: true } });
  expect(params.lora_adapter).toEqual(adapter);
  expect(params.lora?.scale).toBe(0.75);
  expect(params.flash?.score).toContain("V: Vocal");
  expect(params.flash?.plan_caption).toBeTruthy();
  expect(creativityOf(params.flash?.sampling)).toBe(2);
});

it("keeps the song's LoRA metadata when removing a demo adapter", async () => {
  const { params } = await backend.song("demo-vocals");
  const id = params.lora!.id;
  await backend.removeLora(id);
  expect((await backend.modelCatalog()).loras?.some(item => item.id === id)).toBe(false);
  expect((await backend.song("demo-vocals")).params.lora_adapter?.id).toBe(id);
});

it("simulates a local file or folder in memory without granting consent or adding duplicates", async () => {
  vi.stubGlobal("confirm", vi.fn().mockReturnValueOnce(false).mockReturnValue(true));
  expect(await flashApi.importLora("Demo", false)).toBeNull();
  const file = await flashApi.importLora("Demo", false);
  const folder = await flashApi.importLora("Demo", true);
  expect(await flashApi.importLora("Demo", true)).toBe(folder);
  expect(file).not.toBe(folder);
  const adapters = (await backend.modelCatalog()).loras!;
  expect(adapters.map(adapter => adapter.id)).toEqual(expect.arrayContaining([file, folder]));
  expect(adapters).toHaveLength(4);
  expect(adapters.every(adapter => adapter.source.local)).toBe(true);
  expect(await flashApi.terms()).toMatchObject({ accepted: false, record: null });
});

it("previews the available Flash actions without writing a song", async () => {
  expect((await backend.songs({ q: "Demo ·" })).length).toBe(6);
  expect(flashResult(await backend.song("demo-vocals"))?.score).toContain("V: Vocal");
  expect(flashResult(await backend.song("demo-instrumental"))?.score).not.toContain("V: Vocal");
  expect(await flashApi.continuation("demo-official")).toEqual({ retake: true, extend: false });
  expect(await flashApi.continuation("demo-draft")).toEqual({ retake: true, extend: false });
  expect(await flashApi.continuation("demo-vocals")).toEqual({ retake: true, extend: true });
  expect((await backend.song("demo-extended")).params.flash?.retake).toMatchObject({ song_id: "demo-vocals", extend: true });
  await flashApi.selectQuality("demo-vocals", 8);
  expect((await backend.song("demo-vocals")).params.inference_steps).toBe(8);
  const { running, progress } = await backend.queue();
  expect(progress).toMatchObject({ job_id: running[0].id, overall_percent: 42 });
  expect(await flashApi.cancelRerender(running[0].id)).toBe(true);
  expect((await backend.queue()).progress).toBeNull();
});

it("lets the master preview play a passage pair and stop it", async () => {
  const bytes = await backend.previewMaster("demo-vocals", defaultMasterOptions, 1);
  expect(new DataView(bytes).getUint32(0, true)).toBe(48000);
  expect((bytes.byteLength - 4) % 16).toBe(0);
  await expect(backend.cancelMasterPreview(1)).resolves.toBeNull();
});

it("keeps a training dataset with recordings from files and the library", async () => {
  const [demo] = await trainingApi.datasets();
  expect(demo).toMatchObject({ recordings: 5, ready: false });
  const id = await trainingApi.create("Second");
  await trainingApi.importSong(id, "demo-vocals");
  const [recording] = (await trainingApi.dataset(id)).recordings;
  expect(recording).toMatchObject({ trains_only: "ace-music-flash", issues: ["usage_right"] });
  await trainingApi.splitClip(recording.clips[0].id, 10);
  expect((await trainingApi.dataset(id)).recordings[0].clips.length).toBeGreaterThan(1);
  expect((await trainingApi.recordingAudio(recording.id)).url).toMatch(/^blob:/);
});

it("runs a training of the finished dataset and lets the next one wait", async () => {
  const [trainer] = await jobsApi.trainers("demo-ready"), { options } = trainer.lengths[1];
  expect(await jobsApi.check("demo-ready", trainer.id, options)).toMatchObject({ problems: [] });
  const id = await jobsApi.start("demo-ready", trainer.id, options);
  await jobsApi.start("demo-ready", trainer.id, options);
  expect((await jobsApi.list("demo-ready")).map(({ status }) => status)).toEqual(["queued", "running", "done"]);
  expect(await backend.queue()).toMatchObject({ queued: 1, running: [{ id, kind: "training" }] });
  await jobsApi.stop(id);
  expect((await jobsApi.list("demo-ready"))[1].status).toBe("stopped");
});

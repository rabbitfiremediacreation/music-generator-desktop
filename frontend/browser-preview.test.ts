// @vitest-environment happy-dom
import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { backend } from "./backend";
import { installBrowserPreview } from "./browser-preview";
import { previewAudio } from "./browser-preview-audio";
import { flashApi } from "./flash/api";
import { flashResult } from "./flash/profile";
import { creativityOf } from "./flash/sampling";
import { flashVersion } from "./flash/versions";
import { effectApi } from "./mastering/effect/api";
import { defaultMasterOptions, MASTER_TRACKS } from "./mastering/types";
import { trainingApi } from "./training/api";
import { adaptersApi } from "./training/adapters/api";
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
  expect(await backend.importLora("Demo", false)).toBeNull();
  const file = (await backend.importLora("Demo", false))!.id;
  const folder = (await backend.importLora("Demo", true))!.id;
  expect((await backend.importLora("Demo", true))!.id).toBe(folder);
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

it("keeps all live demo tracks aligned with the player and responds to preset changes", async () => {
  const info = await backend.openMasterMonitor("demo-vocals", 7, true);
  expect(info).toMatchObject({ start: 28, seconds: 20 });
  expect(Object.keys(info.tracks)).toEqual(MASTER_TRACKS);
  const source = new Int16Array(previewAudio(48), 44);
  const mix = new Int16Array(source.length);
  for (const role of MASTER_TRACKS) {
    const track = new Int16Array(await backend.masterMonitorTrack(7, role), 44);
    expect(track.length).toBe(source.length);
    expect(track.some(value => value !== 0)).toBe(true);
    for (let i = 0; i < mix.length; i++) mix[i] += track[i];
  }
  expect(mix.every((value, i) => value === source[i])).toBe(true);
  const standard = await backend.masterMonitorPlan(7, defaultMasterOptions);
  const warm = await backend.masterMonitorPlan(7, { ...defaultMasterOptions, preset: "warm" });
  expect(warm.balance).not.toEqual(standard.balance);
  await backend.closeMasterMonitor(7);
  await expect(backend.masterMonitorTrack(7, "vocals")).rejects.toThrow("master_tracks_missing");
});

it("lets the master preview play a passage pair and stop it", async () => {
  const bytes = await backend.previewMaster("demo-vocals", defaultMasterOptions, "loudest", 1);
  const packet = new DataView(bytes);
  expect(packet.getUint32(0, true)).toBe(48000);
  expect(packet.getUint32(4, true)).toBe(0xffffffff);
  const audioBytes = packet.getUint32(8, true);
  expect(audioBytes).toBe(48000 * 8 * 16);
  expect(bytes.byteLength - 12 - audioBytes).toBe(8 * 25 * 8 * 4);
  await expect(backend.cancelMasterPreview(1)).resolves.toBeNull();
});

it("shows effects after a search and keeps a window open until it is closed", async () => {
  expect((await effectApi.search(1)).effects.length).toBeGreaterThan(1);
  const { effects: [effect], broken } = await effectApi.check("/Library/Audio/Plug-Ins/VST3/Licensed EQ.vst3", 2);
  expect(broken).toHaveLength(1);
  const changes: unknown[] = [];
  const window = effectApi.open("demo-vocals", defaultMasterOptions, effect, 3, change => {
    changes.push(change);
    void effectApi.stop(3);
  });
  expect(await window).toBeTruthy();
  expect(changes).toEqual(["opened"]);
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

it("takes over an adapter once and compares the finished training", async () => {
  const [{ id, samples }] = await jobsApi.list("demo-ready");
  expect(samples).toHaveLength(6);
  const adapter = await adaptersApi.takeOver(id, 250, "Harbour");
  expect((await adaptersApi.takeOver(id, 250, "Another name")).source.repository).toBe("Harbour");
  expect((await backend.modelCatalog()).loras).toContainEqual(adapter);
  expect((await adaptersApi.offer(id)).held_out).not.toBeNull();
  await adaptersApi.compare(id, { steps: [250], strength: 1, neutral: "Quiet piano" });
  const queued = (await jobsApi.list("demo-ready"))[0].samples;
  expect(queued.map(({ status }) => status)).toEqual(["done", "done", "running", "queued"]);
  expect(await backend.queue()).toMatchObject({ queued: 1, running: [{ kind: "comparison" }] });
  await adaptersApi.stopSamples(queued.slice(2).map(sample => sample.id));
  expect((await backend.queue()).running).not.toContainEqual(expect.objectContaining({ kind: "comparison" }));
});

it("deletes demo songs in memory and refuses one that is still being rendered", async () => {
  await backend.remove("preview-1");
  await expect(backend.song("preview-1")).rejects.toThrow("Song not found");
  const busy = (await backend.songs({})).find(song => song.renditions?.some(item => item.status === "running"))!;
  await expect(backend.remove(busy.id)).rejects.toThrow("Cancel the song before deleting it");
  expect((await backend.song(busy.id)).id).toBe(busy.id);
});

it("opens the mixer for the original recording without a saved stem project", async () => {
  const { stemApi } = await import("./stems");
  await expect(stemApi.latestProject("preview-1")).rejects.toThrow("stem_project_missing");
  expect(await stemApi.jobs()).toEqual([]);
  expect(await backend.workQueue()).toMatchObject({ downloads: [], download_limit: 1 });
  expect(await backend.completedWork(0)).toEqual({ jobs: [], next_offset: null });
});

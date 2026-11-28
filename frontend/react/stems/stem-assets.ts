import { stemApi, type StemProject } from "../../stems";
import type { DecodeRequest, DecodeResult } from "./stem-decode-worker";
import DecodeWorker from "./stem-decode-worker?worker";
import type { StereoEnvelope } from "./stereo-envelope";
import type { Pcm } from "./transport-core";

type AssetResult = { waveform: StereoEnvelope } | { error: unknown };
interface AssetEntry { abort: AbortController; failed: boolean; result: Promise<AssetResult> }

/** Load one WAV at a time and leave its decoded PCM with the audio graph. */
export class StemAssets {
  private readonly entries = new Map<string, AssetEntry>();
  private queue: Promise<unknown> = Promise.resolve();
  private worker?: Worker;

  constructor(
    private id: string,
    private project: Pick<StemProject, "frames" | "rate">,
    private send: (asset: string, pcm: Pcm) => void,
    private songAudio?: Pcm,
  ) {}

  update(assets: Set<string>, retry: boolean) {
    for (const [asset, entry] of this.entries) {
      if (!assets.has(asset) || (retry && entry.failed)) {
        entry.abort.abort();
        this.entries.delete(asset);
      }
    }
    return Promise.all(Array.from(assets, async asset => [asset, await this.get(asset).result] as const));
  }

  dispose() {
    for (const entry of this.entries.values()) entry.abort.abort();
    this.entries.clear();
    this.stopWorker();
  }

  private get(asset: string) {
    const existing = this.entries.get(asset);
    if (existing) return existing;

    const abort = new AbortController();
    const entry: AssetEntry = {
      abort, failed: false,
      result: this.queue.then(() => this.load(asset, abort.signal)).catch(error => {
        entry.failed = true;
        return { error };
      }),
    };
    this.entries.set(asset, entry);
    this.queue = entry.result;
    void entry.result.then(() => {
      if (this.queue === entry.result) this.stopWorker();
    });
    return entry;
  }

  private async load(asset: string, signal: AbortSignal): Promise<AssetResult> {
    signal.throwIfAborted();
    const input = this.songAudio ? copyPcm(this.songAudio) : await this.fetch(asset, signal);
    signal.throwIfAborted();
    const result = await this.decode({ ...this.project, ...input }, signal);
    signal.throwIfAborted();
    if ("error" in result) throw new Error(result.error);
    this.send(asset, result.pcm);
    return { waveform: result.waveform };
  }

  private async fetch(asset: string, signal: AbortSignal) {
    const url = await stemApi.projectAudio(this.id, asset);
    signal.throwIfAborted();
    const response = await fetch(url, { signal });
    if (!response.ok) throw new Error("stem_asset_missing");
    return { bytes: await response.arrayBuffer() };
  }

  private decode(input: DecodeRequest, signal: AbortSignal) {
    const worker = this.worker ??= new DecodeWorker();
    return new Promise<DecodeResult>((resolve, reject) => {
      const clean = () => {
        signal.removeEventListener("abort", abort);
        worker.onmessage = worker.onerror = worker.onmessageerror = null;
      };
      const fail = (error: unknown) => {
        clean();
        this.stopWorker();
        reject(error);
      };
      const abort = () => fail(signal.reason);
      signal.addEventListener("abort", abort, { once: true });
      worker.onmessage = event => { clean(); resolve(event.data as DecodeResult); };
      worker.onerror = worker.onmessageerror = () => fail(new Error("stem_audio_unavailable"));
      const buffers = "bytes" in input ? [input.bytes] : [...new Set([input.pcm.left.buffer, input.pcm.right.buffer])];
      try { worker.postMessage(input, buffers); }
      catch (cause) { fail(cause); }
    });
  }

  private stopWorker() {
    this.worker?.terminate();
    this.worker = undefined;
  }
}

function copyPcm({ left, right }: Pcm) {
  const copied = left.slice();
  return { pcm: { left: copied, right: left === right ? copied : right.slice() } };
}

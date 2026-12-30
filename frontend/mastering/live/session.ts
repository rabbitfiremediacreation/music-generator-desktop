import { backend } from "../../backend";
import type { Song } from "../../types";
import type { Deck } from "../deck";
import { MASTER_TRACKS } from "../types";
import type { InsertRoute } from "./bridge";
import { createGraph, type LiveGraph } from "./graph";
import type { LiveMeters, LiveSettings, MasterPlan, Recordings } from "./types";

type Controls = Pick<LiveSettings, "options" | "proposal" | "original" | "matchLoudness">;
type Events = { meters: (levels: LiveMeters) => void; ready: (info: Recordings) => void; error: (error: unknown) => void };
let requests = Date.now();

/** Only these controls change the native decisions. Fader, EQ and compressor movements go
 * straight to the audio thread, even while a new style is being measured. */
function planKey({ options: o }: Controls) {
  return JSON.stringify([o.preset, o.style, o.curve?.id, o.style_amount, o.maximizer, o.loudness, o.exciter, o.transients]);
}

/** Own the temporary connections for one dialog. Closing it restores the library deck. */
export class LiveSession {
  private readonly request = ++requests;
  private controls?: Controls;
  private graph?: LiveGraph;
  private insert?: InsertRoute;
  private recordings?: Recordings;
  private available?: Recordings;
  private plan?: MasterPlan;
  private connection?: ReturnType<Deck["monitorThrough"]>;
  private key = "";
  private lastSent = "";
  private pending = false;
  private closed = false;

  constructor(private deck: Deck, private events: Events) {}

  async open(song: Song, tracks: boolean) {
    try {
      const { deck } = this;
      const [info, original] = await Promise.all([
        backend.openMasterMonitor(song.id, this.request, tracks), deck.original(song),
      ]);
      if (this.closed) return;
      const graph = await createGraph(deck.context, meters => {
        if (!this.closed && !deck.paused) this.events.meters(meters);
      });
      if (this.closed) return graph.dispose();
      this.graph = graph;
      graph.insert(this.insert);
      this.recordings = { ...info, tracks: {} };
      if (Object.keys(info.tracks).length) this.available = info;
      await this.refresh();
      if (this.closed || !this.plan) return;
      this.connection = deck.monitorThrough({ ...graph, buffers: [original] });
      this.events.ready(this.recordings);
      await this.loadTracks();
    } catch (error) {
      this.fail(error);
    }
  }

  setInsert(route?: InsertRoute) {
    if (this.closed) return;
    this.insert = route;
    this.graph?.insert(route);
  }

  update(controls: Controls) {
    this.controls = controls;
    if (!this.graph || this.closed) return;
    if (this.plan) this.send();
    if (this.available) void this.loadTracks().catch(error => this.fail(error));
    void this.refresh().catch(error => this.fail(error));
  }

  /** Stereo is ready first. Transfer the stems once, on demand, while playback continues. */
  private async loadTracks() {
    if (!this.connection || !this.available || !this.controls?.options.tracks || !this.controls.proposal) return;
    const info = this.available;
    this.available = undefined;
    const buffers: AudioBuffer[] = [];
    for (const role of MASTER_TRACKS) {
      const bytes = await backend.masterMonitorTrack(this.request, role);
      if (this.closed) return;
      buffers.push(await this.deck.context.decodeAudioData(bytes));
      if (this.closed) return;
    }
    this.connection.addTracks(buffers);
    this.recordings = info;
    this.send();
    this.events.ready(info);
  }

  /** Coalesce intermediate settings and discard answers that belong to a superseded preset. */
  private async refresh() {
    if (this.pending) return;
    this.pending = true;
    try {
      while (this.controls && !this.closed && this.key !== planKey(this.controls)) {
        const key = planKey(this.controls);
        const plan = await backend.masterMonitorPlan(this.request, this.controls.options).catch(error => {
          if (this.controls && key === planKey(this.controls)) throw error;
        });
        if (this.closed) return;
        if (key === planKey(this.controls)) {
          if (!plan) throw new Error("master_preview_failed");
          this.key = key;
          this.plan = plan;
          this.send();
        }
      }
    } finally { this.pending = false; }
  }

  private send() {
    const { controls, recordings, plan } = this;
    if (!controls || !recordings || !plan) return;
    const tracks = controls.options.tracks && !!controls.proposal && Object.keys(recordings.tracks).length > 0;
    const settings = { ...controls, options: { ...controls.options, tracks }, recordings, plan };
    const key = JSON.stringify(settings);
    if (key === this.lastSent) return;
    this.lastSent = key;
    this.graph?.configure(settings);
  }

  private fail(error: unknown) {
    if (this.closed) return;
    this.close();
    this.events.error(error);
  }

  close() {
    if (this.closed) return;
    this.closed = true;
    if (this.connection) this.connection.close();
    else this.graph?.dispose();
    void backend.closeMasterMonitor(this.request).catch(() => {});
  }
}

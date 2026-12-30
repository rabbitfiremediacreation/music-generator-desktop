import { StereoFilter, equalizer } from "../../react/stems/dsp-filters";
import { StereoDelay } from "../../react/stems/dsp-delay";
import { LiveFrequencyDynamics } from "../../react/stems/dsp-frequency-dynamics";
import { Smoothed } from "../../react/stems/dsp-smoothed";
import { Dynamics, amplitude } from "../../react/stems/dsp-strip";
import { MASTER_BANDS, NEUTRAL_TRANSIENTS } from "../limits";
import type { MasterTrack } from "../types";
import type { DynamicEqBand } from "../../stems";
import { Exciter } from "./exciter";
import { Transients } from "./transients";
import type { LiveSettings } from "./types";

/** Low-latency approximation of the render's spectral analysis using the mixer's dynamic EQ.
 * The bass control acts on the bass stem, or on the complete mix in stereo mode. */
function bands({ options }: LiveSettings, loudness: number, role?: MasterTrack) {
  const bands: DynamicEqBand[] = [];
  const bass = (options.low_end ?? 0) / 100;
  if (bass && (role === "bass" || !options.tracks)) {
    bands.push({ frequency_hz: 72, q: .68, threshold_db: loudness + 3, reduction_db: 6 * bass });
  }
  if (role !== "bass" && options.spectral !== "off" && (role || !options.tracks)) {
    const strong = options.spectral === "strong";
    const depth = (strong ? 8 : 4) * (role === "drums" ? .5 : 1);
    for (const frequency of [240, 2600, 7100]) {
      bands.push({ frequency_hz: frequency, q: 1.4, threshold_db: loudness + (strong ? -3 : 1), reduction_db: depth });
    }
  }
  return { bands };
}

/** The bands of the dynamic EQ exactly as in mastering/dynamic_eq.rs, on the same detector. */
function dynamicBands({ options }: LiveSettings, loudness: number, rate: number, role?: MasterTrack) {
  const bands = options.dynamic_eq?.[role ?? "song"] ?? [];
  return { bands: bands.filter(band => band.reduction > 0 && band.frequency < rate * .45).map((band): DynamicEqBand => ({
    frequency_hz: band.frequency, q: band.q, threshold_db: loudness + band.threshold, reduction_db: band.reduction,
  })) };
}

/** One stem or the stereo bus. All moving filters and gains keep their history. */
export class Channel {
  private readonly filters = [new StereoFilter(), new StereoFilter(), new StereoFilter(), new StereoFilter()];
  private readonly dynamicEq: LiveFrequencyDynamics;
  private readonly exciter?: Exciter;
  private readonly spectral: LiveFrequencyDynamics;
  private readonly compressor: Dynamics;
  private readonly hits: Transients;
  private readonly gain = new Smoothed(1);
  private readonly blend = new Smoothed(1);
  private readonly smooth: number;
  private readonly dry = new Float64Array(2);
  private readonly past: StereoDelay;
  private readonly side = new Float64Array(2);
  private readonly monoBass = new StereoFilter();
  private readonly width = new StereoFilter();

  constructor(private rate: number, private role?: MasterTrack) {
    this.smooth = 1 - Math.exp(-1 / (rate * .008));
    this.dynamicEq = new LiveFrequencyDynamics(rate);
    this.spectral = new LiveFrequencyDynamics(rate);
    this.compressor = new Dynamics(rate);
    this.hits = new Transients(rate);
    if (!role) this.exciter = new Exciter(rate);
    this.past = new StereoDelay(this.delay);
    if (role === "bass") this.monoBass.configure(equalizer("highpass", 120, 0, rate), true);
  }

  /** Only the stereo bus comes later than its input. */
  get delay() { return this.exciter?.delay ?? 0; }

  configure(settings: LiveSettings, instant: boolean) {
    const { plan, options, recordings, proposal } = settings, role = this.role;
    const loudness = role ? recordings.tracks[role] : recordings.loudness;
    const track = role && proposal?.[role] ? options.treatment?.[role] ?? proposal[role] : null;
    const active = loudness != null && (!role || (options.tracks && !!track));
    this.blend.set(active ? 1 : 0, instant);
    this.gain.set(role && options.tracks ? amplitude(options.mix[role]) : 1, instant);
    if (!active) return;
    if (track) {
      MASTER_BANDS.forEach((band, index) => {
        const { frequency, gain } = track.equalizer[band];
        this.filters[index].configure(equalizer(band, frequency, gain, this.rate), instant);
      });
    } else {
      const [bass, warmth, presence, air] = plan.balance;
      this.filters[0].configure(equalizer("low", 90, bass, this.rate), instant);
      this.filters[1].configure(equalizer("mid", 300, warmth, this.rate), instant);
      this.filters[2].configure(equalizer("high", 5000, presence, this.rate), instant);
      this.filters[3].configure(equalizer("high", 10000, air, this.rate), instant);
    }
    const comp = track?.compressor;
    this.compressor.configure(0, 0, {
      threshold_db: comp ? loudness + comp.threshold : plan.threshold, ratio: comp?.ratio ?? plan.ratio,
      attack_ms: comp?.attack_ms ?? 20, release_ms: comp?.release_ms ?? 200, knee_db: 6, mix: 100,
    }, instant);
    this.hits.amounts = track ? track.transients ?? NEUTRAL_TRANSIENTS : plan.impact;
    this.dynamicEq.configure(dynamicBands(settings, loudness, this.rate, role), 0, instant);
    this.exciter?.configure(plan.exciter, instant);
    if (!role) this.width.configure(equalizer("high", 250, (options.tiktok ?? "off") === "off" ? plan.width : 0, this.rate), instant);
    this.spectral.configure(bands(settings, loudness, role), role === "vocals" && options.spectral === "strong" ? 50 : 0, instant);
  }

  process(pair: Float64Array) {
    const wet = this.blend.next(this.smooth), gain = this.gain.next(this.smooth);
    const { dry } = this;
    dry.set(pair);
    this.past.process(dry);
    if (!wet) {
      pair[0] = dry[0] * gain;
      pair[1] = dry[1] * gain;
      return;
    }
    this.dynamicEq.process(pair, this.smooth);
    this.exciter?.process(pair, this.smooth);
    this.spectral.process(pair, this.smooth);
    for (let i = 0; i < (this.role ? 3 : 4); i++) this.filters[i].process(pair, this.smooth);
    if (!this.role) this.filterSide(pair, this.width);
    this.compressor.compress(pair);
    if (!this.role || this.role === "drums") this.hits.process(pair);
    if (this.role === "bass") this.filterSide(pair, this.monoBass);
    pair[0] = (dry[0] + (pair[0] - dry[0]) * wet) * gain;
    pair[1] = (dry[1] + (pair[1] - dry[1]) * wet) * gain;
  }

  /** The counterpart of `Side` in src-tauri/src/mastering/width.rs. */
  private filterSide(pair: Float64Array, filter: StereoFilter) {
    const { side } = this, mid = (pair[0] + pair[1]) / 2;
    side[0] = (pair[0] - pair[1]) / 2;
    filter.process(side, this.smooth);
    pair[0] = mid + side[0];
    pair[1] = mid - side[0];
  }
}

import { SceneClock } from "../../../../../frontend/cybertek/scene-clock";
import { fadeColors, type Rgb, type SceneColors } from "../../../../../frontend/cybertek/scene-colors";
import { SceneRenderer } from "../../../../../frontend/cybertek/scene-renderer";
import { cyberEffects, defaultCyberSettings, type CyberScene, type CyberSettings } from "../../../../../frontend/cybertek/settings";
import { readCurve } from "../../../../../frontend/cybertek/song-curve";
import { bandCount, readSpectrum } from "../../../../../frontend/cybertek/spectrum";
import { cityPalettes, type CityPalette } from "../../data/city";
import type { Moment } from "../demoPlayer";

const BAND_FALL_PER_SECOND = 5;
/** From this power on the city uses every effect of the theme. */
const ALL_EFFECTS_POWER = .75;
const COLOR_TURN_SECONDS = 4;

const rgb = (hex: string): Rgb => {
  const value = parseInt(hex.slice(1), 16);
  return [(value >> 16 & 255) / 255, (value >> 8 & 255) / 255, (value & 255) / 255];
};

/** The four lights of a palette. With every turn they swap places, like the color change of the app. */
function paletteColors(id: CityPalette, turn = 0): SceneColors {
  const { base, lights } = cityPalettes.find(palette => palette.id === id)!;
  const light = (place: number) => rgb(lights[(place + turn) % lights.length]!);
  return { base: rgb(base), neonA: light(0), neonB: light(1), neonC: light(2), neonD: light(3) };
}

/** The CyberTek scene of the app behind the page. It moves with the music that `listen` hears. */
export class City {
  readonly #renderer: SceneRenderer;
  readonly #clock = new SceneClock((seconds, elapsed) => this.#draw(seconds, elapsed));
  readonly #heard = new Float32Array(bandCount);
  readonly #bands = new Float32Array(bandCount);
  #palette: CityPalette = "prism";
  #colors = paletteColors("prism");
  #settings: CyberSettings = defaultCyberSettings;
  #overdrive = false;
  #still = true;

  /** Throws when the shader does not compile on this machine. */
  constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext, private readonly listen: () => Moment, private readonly onBeat: (beat: number) => void) {
    this.#renderer = new SceneRenderer(canvas, gl);
  }

  /** How far the city is turned up, from 0 to 1. At the top the colors also keep changing places. */
  set power(power: number) {
    const effects = power >= ALL_EFFECTS_POWER ? cyberEffects : defaultCyberSettings.effects;
    this.#settings = { ...defaultCyberSettings, effects, intensity: power * 100 };
    this.#overdrive = power === 1;
    if (this.#still) this.#clock.redraw();
  }

  async show(scene: CyberScene, palette: CityPalette): Promise<void> {
    this.#palette = palette;
    await this.#renderer.load(scene, "none");
    if (this.#still) this.#clock.redraw();
  }

  run(moving: boolean): void {
    this.#still = !moving;
    this.#clock.run(moving ? "full" : "off");
  }

  stop(): void { this.#clock.stop(); }

  redraw(): void { this.#clock.redraw(); }

  dispose(): void {
    this.#clock.stop();
    this.#renderer.dispose();
  }

  /** The bands rise with the music at once and fall slowly, like a meter. */
  #draw(seconds: number, elapsed: number): void {
    const moment = this.#still ? null : this.listen();
    if (moment) readSpectrum(moment.audio, moment.seconds, this.#heard);
    else this.#heard.fill(0);
    const keep = this.#still ? 0 : Math.exp(-elapsed * BAND_FALL_PER_SECOND);
    this.#bands.forEach((value, band) => { this.#bands[band] = Math.max(this.#heard[band]!, value * keep); });
    const target = paletteColors(this.#palette, this.#overdrive ? Math.floor(seconds / COLOR_TURN_SECONDS) : 0);
    this.#colors = this.#still ? target : fadeColors(this.#colors, target, elapsed);
    this.#renderer.draw({
      seconds, still: this.#still, settings: this.#settings, colors: this.#colors,
      bands: this.#bands, curve: moment && readCurve(moment.audio, moment.seconds), covered: 0,
    });
    this.onBeat((this.#bands[0]! + this.#bands[1]! + this.#bands[2]!) / 3);
  }
}

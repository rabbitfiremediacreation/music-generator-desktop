import { stormFlash } from "slop3.js/simulation/lightning";
import { glProgram } from "slop3.js/webgl/program";
import { curvePoints } from "./song-curve";
import { cyberEffects, type CyberCharacter, type CyberScene, type CyberSettings } from "./settings";
import type { SceneColors } from "./scene-colors";
import { fragment, vertex } from "./scene-shader";
import { blendTraits, sceneTraits } from "./scene-traits";
import { SongHistory } from "./song-history";
import { Stage } from "./stage";
import { createTable, createTexture, loadPicture, uploadPicture, uploadTable } from "./textures";

type TextureName = "scene0" | "scene1" | "cast0" | "cast1" | "drone" | "history";

export interface SceneFrame {
  seconds: number;
  /** The clock stands still, so nothing may wait for a transition. */
  still: boolean;
  settings: CyberSettings;
  colors: SceneColors;
  /** Loudness per band from 0 to 1. */
  bands: Float32Array;
  /** Frequency curve that sounds now, or null without music. */
  curve: Float32Array | null;
  /** Height in CSS pixels that the player covers at the lower edge. */
  covered: number;
}

// Grain, scanlines and the 30 Hz clock hide the difference to a full Retina buffer, which costs four times as much.
const maxPixelRatio = 1;
const stormSeed = 909;

/** Draws the CyberTek scenes into a canvas. The caller owns the clock. */
export class SceneRenderer {
  readonly #canvas: HTMLCanvasElement;
  readonly #gl: WebGL2RenderingContext;
  readonly #program: ReturnType<typeof glProgram>;
  /** Bindings by the slot of the current scene and then of the current character. */
  readonly #bind: readonly (readonly (() => void)[])[];
  readonly #locations = new Map<string, WebGLUniformLocation | null>();
  readonly #textures: Record<TextureName, WebGLTexture>;
  readonly #scenes = new Stage<CyberScene>(async (scene, slot) =>
    sceneTraits[scene].kind === 0 ? this.#picture(`scene${slot}`, scene) : undefined);
  readonly #cast = new Stage<CyberCharacter>(async (character, slot) =>
    character === "none" ? undefined : this.#picture(`cast${slot}`, character));
  readonly #drone = new Stage<"drone">(() => this.#picture("drone", "drone"));
  readonly #history = new SongHistory();
  readonly #aspects: Partial<Record<TextureName, number>> = {};
  #disposed = false;

  /** Throws when the shader does not compile on this machine. */
  constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.#canvas = canvas;
    this.#gl = gl;
    this.#program = glProgram(gl, {
      vertex, fragment,
      textures: { sceneMap: [0], oldSceneMap: [1], characterMap: [2], leavingMap: [3], droneMap: [4], historyMap: [5] },
    });
    this.#textures = {
      scene0: createTexture(gl), scene1: createTexture(gl), cast0: createTexture(gl), cast1: createTexture(gl),
      drone: createTexture(gl), history: createTable(gl),
    };
    const { scene0, scene1, cast0, cast1, drone, history } = this.#textures;
    const bind = (...textures: WebGLTexture[]) => this.#program.bind(textures.map(texture => ({ texture, target: gl.TEXTURE_2D })));
    this.#bind = [[scene0, scene1], [scene1, scene0]].map(scenes =>
      [[cast0, cast1], [cast1, cast0]].map(cast => bind(...scenes, ...cast, drone, history)));
  }

  /** Load the pictures that this look needs and does not show yet. */
  async load(scene: CyberScene, character: CyberCharacter): Promise<void> {
    await Promise.all([this.#drone.show("drone"), this.#scenes.show(scene), this.#cast.show(character)]);
  }

  draw({ seconds, still, settings, colors, bands, curve, covered }: SceneFrame): void {
    const gl = this.#gl;
    if (this.#history.advance(seconds, curve)) uploadTable(gl, this.#textures.history, this.#history.rows, curvePoints);
    if (!this.#resize()) return;
    const strength = settings.intensity / 100;
    this.#bind[this.#scenes.slot][this.#cast.slot]();
    gl.uniform2f(this.#uniform("resolution"), this.#canvas.width, this.#canvas.height);
    for (const [name, color] of Object.entries(colors)) gl.uniform3f(this.#uniform(name), ...color);
    for (const effect of cyberEffects) {
      gl.uniform1f(this.#uniform(effect), settings.effects.includes(effect) ? strength : 0);
    }
    const scene = this.#sceneUniforms(seconds, still);
    const storm = settings.effects.includes("rain") ? strength * scene.openAir : 0;
    const values = {
      seconds, ...scene, ...this.#castUniforms(seconds, still), ...this.#history.position(seconds),
      flash: stormFlash(stormSeed, seconds, () => storm, () => storm).flash,
      ground: covered / this.#canvas.clientHeight,
      level: (bands[0] + bands[1] + bands[2]) / 3 * strength,
    };
    for (const [name, value] of Object.entries(values)) gl.uniform1f(this.#uniform(name), value);
    gl.uniform1fv(this.#uniform("bands"), bands);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  dispose(): void {
    this.#disposed = true;
    this.#program.dispose();
    Object.values(this.#textures).forEach(texture => this.#gl.deleteTexture(texture));
  }

  /** The first scene appears at once, because there is nothing to replace. */
  #sceneUniforms(seconds: number, still: boolean) {
    const { slot, style, current = "skyline", previous = current } = this.#scenes;
    const sceneChange = previous === current ? 1 : this.#scenes.progress(seconds, still);
    return {
      sceneChange, sceneStyle: style, ...blendTraits(previous, current, sceneChange),
      sceneKind: sceneTraits[current].kind, oldSceneKind: sceneTraits[previous].kind,
      sceneAspect: this.#aspects[`scene${slot}`] ?? 1, oldSceneAspect: this.#aspects[slot === 0 ? "scene1" : "scene0"] ?? 1,
    };
  }

  #castUniforms(seconds: number, still: boolean) {
    const { style, current = "none", previous = "none" } = this.#cast;
    const change = this.#cast.progress(seconds, still);
    return { change, changeStyle: style, character: Number(current !== "none"), leaving: Number(previous !== "none" && change < 1) };
  }

  #uniform(name: string): WebGLUniformLocation | null {
    if (!this.#locations.has(name)) this.#locations.set(name, this.#gl.getUniformLocation(this.#program.program, name));
    return this.#locations.get(name) ?? null;
  }

  /** Fetch a picture now and upload it later, when the stage asks for it. */
  async #picture(name: TextureName, file: string): Promise<() => void> {
    const image = await loadPicture(file);
    return () => {
      if (this.#disposed) return;
      uploadPicture(this.#gl, this.#textures[name], image);
      this.#aspects[name] = image.naturalWidth / image.naturalHeight;
    };
  }

  /** Match the buffer to the layout. Returns false while the workspace is hidden. */
  #resize(): boolean {
    const ratio = Math.min(devicePixelRatio, maxPixelRatio);
    const width = Math.round(this.#canvas.clientWidth * ratio), height = Math.round(this.#canvas.clientHeight * ratio);
    if (!width || !height) return false;
    if (this.#canvas.width !== width || this.#canvas.height !== height) Object.assign(this.#canvas, { width, height });
    this.#gl.viewport(0, 0, width, height);
    return true;
  }
}

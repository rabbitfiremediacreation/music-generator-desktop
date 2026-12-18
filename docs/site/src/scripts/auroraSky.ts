import { auroraGlsl, skyNoiseGlsl } from "slop3.js/webgl/aurora";
import { glProgram } from "slop3.js/webgl/program";
import { starfieldGlsl } from "slop3.js/webgl/starfield";

const FRAME_MS = 1000 / 30;
const MAX_PIXEL_RATIO = 1.5;

const vertex = `#version 300 es
void main() {
  vec2 corner = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}`;

const fragment = `#version 300 es
precision highp float;
uniform vec2 resolution;
uniform float seconds;
uniform float violet;
out vec4 color;
${skyNoiseGlsl}${starfieldGlsl}${auroraGlsl}
void main() {
  vec2 point = gl_FragCoord.xy / resolution;
  float aspect = resolution.x / resolution.y;
  vec3 ray = normalize(vec3((point.x - 0.5) * min(aspect, 2.4) * 0.8, point.y * 0.72 - 0.06, 1.0));
  vec3 light = s3Aurora(ray, vec2(0.0, 1.0), violet, seconds, 0.4, 2.0) * 1.5;
  light += s3Starfield(ray.xy * 0.45, ray.y, 0.75, 1.0);
  light = 1.0 - exp(-light);
  color = vec4(light, max(light.r, max(light.g, light.b)));
}`;

/** Draws a slow aurora behind its siblings. Without WebGL 2 the CSS background stays visible. */
class AuroraSky extends HTMLElement {
  #abort = new AbortController();
  #visible = false;
  #frame = 0;
  #draw?: (milliseconds: number) => void;

  connectedCallback() {
    const canvas = this.appendChild(document.createElement("canvas"));
    const gl = canvas.getContext("webgl2", { antialias: false, powerPreference: "low-power" });
    if (!gl) return;

    this.#draw = this.#createRenderer(canvas, gl);
    const { signal } = this.#abort;
    const motion = matchMedia("(prefers-reduced-motion: reduce)");
    const update = () => this.#run(this.#visible && !document.hidden && !motion.matches);

    const visibility = new IntersectionObserver(([entry]) => { this.#visible = entry!.isIntersecting; update(); });
    const size = new ResizeObserver(() => this.#draw?.(performance.now()));
    visibility.observe(this);
    size.observe(this);
    motion.addEventListener("change", update, { signal });
    document.addEventListener("visibilitychange", update, { signal });
    canvas.addEventListener("webglcontextlost", () => this.#stop(), { signal });
    signal.addEventListener("abort", () => { visibility.disconnect(); size.disconnect(); });
  }

  disconnectedCallback() {
    this.#stop();
  }

  #createRenderer(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    const { program } = glProgram(gl, { vertex, fragment });
    const uniform = (name: string) => gl.getUniformLocation(program, name);
    const resolution = uniform("resolution");
    const seconds = uniform("seconds");
    gl.useProgram(program);
    gl.uniform1f(uniform("violet"), Number(this.dataset.violet));

    return (milliseconds: number) => {
      const ratio = Math.min(devicePixelRatio, MAX_PIXEL_RATIO);
      const width = Math.round(this.clientWidth * ratio);
      const height = Math.round(this.clientHeight * ratio);
      if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height });
      gl.viewport(0, 0, width, height);
      gl.uniform2f(resolution, width, height);
      gl.uniform1f(seconds, milliseconds / 1000);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    };
  }

  #run(active: boolean) {
    cancelAnimationFrame(this.#frame);
    if (!active) return;
    let last = 0;
    const tick = (now: number) => {
      this.#frame = requestAnimationFrame(tick);
      if (now - last < FRAME_MS) return;
      last = now;
      this.#draw?.(now);
    };
    this.#frame = requestAnimationFrame(tick);
  }

  #stop() {
    this.#run(false);
    this.#abort.abort();
    this.#draw = undefined;
    this.replaceChildren();
  }
}

customElements.define("aurora-sky", AuroraSky);

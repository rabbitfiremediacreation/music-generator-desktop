import {
  ACESFilmicToneMapping, ImageBitmapLoader, Mesh, OrthographicCamera, PerspectiveCamera, PMREMGenerator, Scene, SkinnedMesh,
  Texture, TextureLoader, WebGLRenderer, WebGLRenderTarget,
} from "three";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";
import { framing } from "./framing";
import { makeActor } from "./actor";
import { reservoir } from "./water";
import type { Mood, Pose } from "./behavior";
import { artwork } from "./assets";
import { hall } from "./hall";

/** Limit the background texture independently of the live figure and release decoded pixels after upload. */
async function loadExposure(mood: Mood, page: boolean) {
  const url = artwork(mood + ".webp");
  if (typeof createImageBitmap === "undefined") return new TextureLoader().loadAsync(url);
  const loader = new ImageBitmapLoader().setOptions({
    imageOrientation: "flipY", premultiplyAlpha: "none",
    ...!page && { resizeWidth: 1600, resizeHeight: 720, resizeQuality: "high" },
  });
  const image = await loader.loadAsync(url).catch(() => null);
  if (!image) return new TextureLoader().loadAsync(url);
  const texture = new Texture(image);
  texture.onUpdate = () => image.close();
  texture.addEventListener("dispose", () => image.close());
  texture.needsUpdate = true;
  return texture;
}

export async function createRenderer(canvas: HTMLCanvasElement, context: WebGL2RenderingContext, initial: Mood) {
  const renderer = new WebGLRenderer({ canvas, context, alpha: true });
  renderer.toneMapping = ACESFilmicToneMapping;
  const scene = new Scene();
  const camera = new PerspectiveCamera(48, 1, .03, 14);
  const page = Boolean(canvas.closest("archive-stage"));
  const target = new WebGLRenderTarget(1, 1, { samples: 4 });
  const screen = new OrthographicCamera();
  const { layer, uniforms } = reservoir(target.texture);
  const room = new RoomEnvironment();
  const generator = new PMREMGenerator(renderer);
  const reflection = generator.fromScene(room, .04, .1, 100, { size: 64 });
  generator.dispose();
  room.dispose();
  scene.environment = reflection.texture;
  scene.environmentIntensity = .28;
  const surface = canvas.closest<HTMLElement>(".city-page, .observer-scene");
  const [actor, background] = await Promise.all([
    makeActor(scene),
    hall(initial, surface, mood => loadExposure(mood, page)),
  ]);
  const frame = framing(canvas);
  let axis: number | undefined;
  let shift = 0;
  function draw(pose: Pose, mood: Mood, time: number, dt: number) {
    const w = canvas.parentElement!.clientWidth, h = canvas.parentElement!.clientHeight;
    if (!w || !h) return;
    const scale = page
      ? Math.min(Math.max(1.25, devicePixelRatio), Math.sqrt(720000 / (w * h)), 1152 / h)
      : Math.min(1, Math.sqrt(1920 * 1080 / (w * h)));
    const width = Math.max(1, Math.round(w * scale)), height = Math.max(1, Math.round(h * scale));
    const aspect = width / height;
    if (target.width !== width || target.height !== height) {
      renderer.setSize(width, height, false);
      target.setSize(width, height);
      camera.aspect = aspect;
      camera.updateProjectionMatrix();
      uniforms.aspect.value = aspect;
      uniforms.crop.value.set(Math.min(1, aspect / (20 / 9)), Math.min(1, (20 / 9) / aspect));
    }
    const { sun: sunlight, rain, morning } = background.sample(mood, dt);
    uniforms.hall.value = rain;
    uniforms.morning.value = morning;
    const { distance, center, glow } = actor.update(pose, dt, time, sunlight);
    const d = Math.max(distance, .86 / aspect);
    const eyeLine = Math.max(.17, Math.min(.32, 222 / h));
    const y = frame.studio ? Math.max(1, 1.712 - (.5 - eyeLine) * .89 * d) : Math.max(1, 1.84 - .37 * d);
    const close = pose.cue === "glass" || pose.cue === "stare";
    const aim = close ? frame.portrait - frame.center : 0;
    const blend = 1 - Math.exp(-dt * 2.2);
    axis ??= frame.center;
    axis += (frame.center - axis) * blend;
    shift += (aim - shift) * blend;
    const lift = .5 - (pose.focusY ?? .5);
    camera.setViewOffset(width, height, (.5 - axis - shift) * width, lift * height, width, height);
    camera.position.set(0, y, d);
    uniforms.axis.value = axis;
    camera.updateMatrixWorld();
    actor.post(pose, camera, uniforms.crop.value, axis);
    center.project(camera);
    uniforms.core.value.set(.5 + center.x / 2, .5 + center.y / 2, glow);
    uniforms.foot.value = .5 + lift - (y - .06) / (.89046 * d);
    uniforms.pulse.value = pose.pulse;
    uniforms.time.value = time;
    uniforms.sun.value = sunlight;
    uniforms.page.value = Number(pose.focusY !== undefined);
    uniforms.dawn.value = Number(frame.studio);
    renderer.setRenderTarget(target);
    renderer.render(scene, camera);
    renderer.setRenderTarget(null);
    renderer.render(layer, screen);
  }
  function dispose() {
    background.dispose();
    frame.dispose();
    scene.traverse(node => {
      if (!(node instanceof Mesh)) return;
      node.geometry.dispose();
      if (node instanceof SkinnedMesh) node.skeleton.dispose();
      for (const texture of Object.values(node.material)) if (texture instanceof Texture) texture.dispose();
      node.material.dispose();
    });
    for (const resource of [target, reflection, layer.geometry, layer.material, renderer]) resource.dispose();
  }
  return { draw, dispose };
}

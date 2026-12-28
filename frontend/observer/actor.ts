import {
  AnimationMixer, Color, DirectionalLight, Group, HemisphereLight, MathUtils, Mesh,
  MeshStandardMaterial, PointLight, Scene, Vector3, type AnimationAction,
} from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { MeshoptDecoder } from "../../vendor/meshoptimizer/meshopt_decoder_reference.js";
import { correspondence } from "./props";
import { gesture } from "./gesture";
import { cables } from "./cables";
import type { Pose } from "./behavior";
import { artwork } from "./assets";

export async function makeActor(scene: Scene) {
  const loader = new GLTFLoader();
  loader.setMeshoptDecoder(MeshoptDecoder as Parameters<GLTFLoader["setMeshoptDecoder"]>[0]);
  const { scene: rig, animations } = await loader.loadAsync(artwork("observer.glb"));
  const body = new Group();
  body.add(rig);
  const lines = cables(rig);
  const loops = rig.getObjectByName("DorsalCables")!;
  const mail = correspondence(rig);
  const mixer = new AnimationMixer(rig);
  const clips = new Map(animations.map(clip => [clip.name, mixer.clipAction(clip)]));
  const gestureAt = gesture(clips);
  const cords: MeshStandardMaterial[] = [];
  loops.traverse(part => {
    if (!(part instanceof Mesh)) return;
    part.material = part.material.clone();
    cords.push(part.material);
  });
  cords.push(lines.mesh.material);
  for (const material of cords) material.transparent = true;
  const head = rig.getObjectByName("Head")!;
  const animatedHead = head.quaternion.clone();
  const chest = rig.getObjectByName("Chest")!;
  const plates = ["ChestPlate_R", "ChestPlate_L"].map(name => rig.getObjectByName(name)!);
  const rest = plates.map(p => p.quaternion.clone());
  const core = (rig.getObjectByName("HeartEmitter") as Mesh).material as MeshStandardMaterial;
  const iris: MeshStandardMaterial[] = [];
  rig.traverse(node => {
    if (!(node instanceof Mesh)) return;
    node.frustumCulled = false;
    if (node.material.name === "IrisBlades") iris.push(node.material);
  });
  const lamp = new PointLight(0xff9842, .01, .63);
  lamp.position.set(0, .16, .174);
  chest.add(lamp);
  const fill = new HemisphereLight(0xc8eeea, 0x516063, .72);
  const key = new DirectionalLight(0xffeee0, 2.45);
  key.position.set(-4, 6, 3);
  const edge = new DirectionalLight(0xb9f9ff, 4);
  edge.position.set(2, 4, -4);
  scene.add(body, key, fill, edge, lines.mesh, mail.paper);
  let current: AnimationAction | undefined;
  let aperture = 0;
  let tension = 0;
  let distance = 3;
  const gold = new Color(0xffc481), silver = new Color(0xb9f9ff);
  const center = new Vector3();

  const nightKey = new Color(0xe7fff9), dayKey = new Color(0xffd0a1);

  function update(pose: Pose, dt: number, time: number, sunlight: number) {
    const clip = clips.get(pose.clip)!;
    const blend = current ? 1 - Math.exp(-dt * (pose.cue === "generating" ? 1.1 : 2.35)) : 1;
    gestureAt(clip, pose.time, dt);
    current = clip;
    head.quaternion.copy(animatedHead);
    mixer.update(dt);
    animatedHead.copy(head.quaternion);
    head.rotateY(pose.gazeX + Math.sin(time * .65) * .017);
    head.rotateX(pose.gazeY + .011 * Math.cos(time * 1.65));
    distance = pose.focusY !== undefined ? pose.distance : MathUtils.lerp(distance, pose.distance, blend * .57);
    body.position.x = MathUtils.lerp(body.position.x, pose.x, blend);
    const turn = Math.PI - pose.yaw - body.rotation.y;
    body.rotation.y += Math.atan2(Math.sin(turn), Math.cos(turn)) * blend;
    aperture = MathUtils.lerp(aperture, pose.aperture, blend);
    tension = MathUtils.lerp(tension, pose.tension, blend);
    plates.forEach((plate, i) => plate.quaternion.copy(rest[i]));
    plates[0].rotateY(-.906 * aperture);
    plates[1].rotateY(.906 * aperture);
    core.emissiveIntensity = 1 + pose.light * 10;
    lamp.intensity = .078 * pose.light * aperture;
    for (const material of iris) {
      material.emissive.setHex(0x56cfde);
      material.emissiveIntensity = .14 + pose.pulse * 1.9;
    }
    key.color.copy(nightKey).lerp(dayKey, sunlight);
    key.intensity = MathUtils.lerp(1.57, 3.1, sunlight) * pose.power;
    edge.color.copy(silver).lerp(gold, sunlight);
    edge.intensity = 4.2 * pose.power;
    for (const material of cords) material.opacity = 1 - sunlight;
    loops.visible = lines.mesh.visible = sunlight < .999;
    if (lines.mesh.visible) lines.update(tension, time, dt);
    lamp.getWorldPosition(center);
    return { distance, center, glow: pose.light * aperture * Math.max(0, Math.cos(body.rotation.y)) };
  }
  return { update, post: mail.update };
}

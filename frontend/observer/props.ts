import {
  CanvasTexture, Color, DoubleSide, Mesh, MeshStandardMaterial, PlaneGeometry,
  SRGBColorSpace, Vector3, type Object3D, type PerspectiveCamera, type Vector2,
} from "three";
import type { Pose } from "./behavior";

/** A folded ivory envelope, with a seal to keep it legible against the sun. */
function envelope() {
  const page = document.createElement("canvas");
  page.width = 384;
  page.height = 240;
  const pen = page.getContext("2d")!;
  pen.fillStyle = "#dbcaa5";
  pen.fillRect(0, 0, 384, 240);
  pen.lineWidth = 3;
  pen.strokeStyle = "#a58b5f";
  pen.stroke(new Path2D("M0 240 L192 78 L384 240"));
  const flap = new Path2D("M0 0 L192 149 L384 0 Z");
  pen.fillStyle = "#fff4d8";
  pen.fill(flap);
  pen.stroke(flap);
  pen.fillStyle = "#923831";
  pen.beginPath();
  pen.arc(192, 139, 24, 0, 2 * Math.PI);
  pen.fill();
  const map = new CanvasTexture(page);
  map.colorSpace = SRGBColorSpace;
  return new Mesh(new PlaneGeometry(.25, .156), new MeshStandardMaterial({
    map, side: DoubleSide, emissive: new Color(0xffc270), emissiveIntensity: .24, emissiveMap: map,
  }));
}

/** The shelf is part of the photograph. Invert its crop to land the letter in a lit compartment. */
export function correspondence(actor: Object3D) {
  const paper = envelope();
  const finger = actor.getObjectByName("Index2_R")!;
  const destination = new Vector3();
  function update(pose: Pose, camera: PerspectiveCamera, crop: Vector2, axis: number) {
    paper.visible = pose.letter > 0;
    if (!paper.visible) return;
    finger.getWorldPosition(paper.position);
    paper.position.y += .04;
    paper.position.z += .025;
    const { file, sink } = pose;
    if (file) {
      const margin = (1 - crop.x) / 2;
      const offset = Math.min(margin, Math.max(-margin, (.5 - axis) * crop.x));
      const x = Math.min(.95, .5 + (.222 - offset) / crop.x);
      destination.set(2 * x - 1, -.076 / crop.y, .5).unproject(camera);
      destination.sub(camera.position).multiplyScalar(-(camera.position.z + 4) / destination.z);
      paper.position.lerp(destination.add(camera.position), file);
      paper.position.y += .32 * Math.sin(Math.PI * file);
    }
    paper.position.y += (-.08 - paper.position.y) * sink;
    paper.position.x += .2 * sink;
    paper.rotation.set(-.18 - sink, -.82 - .48 * file, .12 + sink * .34 + .2 * file);
    paper.scale.setScalar(.87 * pose.letter * (1 - .73 * file));
    paper.material.emissiveIntensity = .24 + file * .32;
  }
  return { paper, update };
}

import { BufferAttribute, BufferGeometry, Mesh, MeshStandardMaterial, Vector3, type Object3D } from "three";

const segments = 30;
const strands = 6;
const sides = 6;

/** Six tubes share a draw call. The sockets follow the chest while the free ends trail in the pool. */
export function cables(actor: Object3D) {
  const geometry = new BufferGeometry();
  const coords = new BufferAttribute(new Float32Array(strands * (segments + 1) * sides * 3), 3);
  const faces = [];
  for (let i = 0; i < strands; i++) {
    for (let j = 0; j < segments; j++) {
      const ring = sides * (i * (segments + 1) + j);
      for (let k = 0; k < sides; k++) {
        const a = ring + k, b = ring + (k + 1) % sides;
        faces.push(a, b, a + sides, b, b + sides, a + sides);
      }
    }
  }
  geometry.setIndex(faces);
  geometry.setAttribute("position", coords);
  const mesh = new Mesh(geometry, new MeshStandardMaterial({ color: 0x263336, metalness: .48, roughness: .34 }));
  mesh.frustumCulled = false;
  const chest = actor.getObjectByName("Chest")!;
  const socket = new Vector3(), tangent = new Vector3(), across = new Vector3(), up = new Vector3();
  const back = new Vector3(0, 0, 1);
  const circle = Array.from({ length: sides }, (_, i) => [Math.cos(i * Math.PI / 3), Math.sin(i * Math.PI / 3)]);
  const path = Array.from({ length: segments + 1 }, () => new Vector3());

  const trail = Array.from({ length: strands }, () => new Vector3());
  function update(tension: number, time: number, dt: number) {
    let v = 0;
    for (let i = 0; i < strands; i++) {
      const side = i < 3 ? -1 : 1;
      const offset = i % 3;
      chest.localToWorld(socket.set(.103 * side, .205 + offset * .01, -.119));
      const span = .46 + offset * .21 + (side > 0 ? .11 : 0);
      const tail = trail[i];
      tail.lerp(socket, tail.y ? 1 - Math.exp(-dt * (1.45 + .22 * offset)) : 1);
      const slack = (.18 + .04 * offset) * (1 - tension);
      for (let j = 0; j <= segments; j++) {
        const u = j / segments;
        const arc = Math.sin(Math.PI * u);
        const sway = .04 * Math.sin(time * .65 - u * 2 + i) * arc;
        const x = socket.x + (tail.x - socket.x) * u + side * (u * span + slack * arc + .18 * u ** 5) + sway;
        const y = socket.y * (1 - u) + arc * (slack - .37 * u) - .06 * u;
        const z = socket.z + u * (tail.z - socket.z - .64 - offset * .25);
        path[j].set(x, y, z);
      }
      path.forEach((point, j) => {
        tangent.subVectors(path[Math.min(j + 1, segments)], path[Math.max(0, j - 1)]).normalize();
        across.crossVectors(tangent, back).normalize();
        up.crossVectors(tangent, across);
        const radius = offset === 1 ? .009 : .005;
        for (const [a, b] of circle) {
          coords.setXYZ(v++, point.x + radius * (a * across.x + b * up.x),
            point.y + radius * (a * across.y + b * up.y), point.z + radius * (a * across.z + b * up.z));
        }
      });
    }
    coords.needsUpdate = true;
    geometry.computeVertexNormals();
  }
  return { mesh, update };
}

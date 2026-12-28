import { vi } from "vitest";

/** Select the 2D overload explicitly even when WebGPU types are installed. */
export function spyOnCanvas2D() {
  const canvas: { getContext(type: "2d"): CanvasRenderingContext2D | null } = HTMLCanvasElement.prototype;
  return vi.spyOn(canvas, "getContext");
}

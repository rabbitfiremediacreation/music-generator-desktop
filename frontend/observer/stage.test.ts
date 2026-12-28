import { afterEach, describe, expect, it, vi } from "vitest";
import { mount, type Controls } from "./stage";

const renderer = vi.hoisted(() => ({ draw: vi.fn(), dispose: vi.fn() }));
vi.mock("./renderer", () => ({ createRenderer: () => renderer }));

function setup(reduced: boolean, supportsGL: boolean) {
  const state: Controls = {
    activity: "idle", level: "alive", progress: 0, sound: 0, seed: 2026, elapsed: 0,
    pointer: [0, 0], audio: () => 0, mood: "rain", speed: 1,
  };
  const doc = Object.assign(new EventTarget(), { hidden: false });
  const canvas = Object.assign(new EventTarget(), { hidden: true, getContext: vi.fn(() => supportsGL ? { isContextLost: () => false } : null) });
  const media = Object.assign(new EventTarget(), { matches: reduced });
  const frames = new Map<number, FrameRequestCallback>();
  let seq = 0;
  vi.stubGlobal("document", doc);
  vi.stubGlobal("matchMedia", () => media);
  vi.stubGlobal("requestAnimationFrame", (fn: FrameRequestCallback) => { frames.set(++seq, fn); return seq; });
  vi.stubGlobal("cancelAnimationFrame", (id: number) => frames.delete(id));
  vi.stubGlobal("IntersectionObserver", class {
    constructor(private callback: (entries: { isIntersecting: boolean }[]) => void) {}
    observe() { this.callback([{ isIntersecting: true }]); }
    disconnect() {}
  });
  const stop = mount(canvas as unknown as HTMLCanvasElement, state, vi.fn());
  return { canvas, frames, doc, media, stop };
}

afterEach(() => {
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});

describe("motion policy", () => {
  it("does not initialize WebGL when motion is reduced", () => {
    const { canvas, frames, stop } = setup(true, true);
    expect(canvas.getContext).not.toHaveBeenCalled();
    expect(canvas.hidden).toBe(true);
    expect(frames.size).toBe(0);
    stop();
  });
  it("keeps the poster without WebGL 2", () => {
    const { canvas, frames, stop } = setup(false, false);
    expect(canvas.hidden).toBe(true);
    expect(frames.size).toBe(0);
    stop();
  });
  it("pauses a hidden tab and releases resources on a motion preference change", async () => {
    const { canvas, doc, media, frames, stop } = setup(false, true);
    await vi.waitFor(() => expect(frames.size).toBe(1));
    stop.pause(true);
    expect(frames.size).toBe(0);
    stop.pause(false);
    expect(frames.size).toBe(1);
    doc.hidden = true;
    doc.dispatchEvent(new Event("visibilitychange"));
    expect(frames.size).toBe(0);
    doc.hidden = false;
    doc.dispatchEvent(new Event("visibilitychange"));
    expect(frames.size).toBe(1);
    media.matches = true;
    media.dispatchEvent(new Event("change"));
    expect(canvas.hidden).toBe(true);
    expect(renderer.dispose).toHaveBeenCalledOnce();
    expect(frames.size).toBe(0);
    stop();
  });
});

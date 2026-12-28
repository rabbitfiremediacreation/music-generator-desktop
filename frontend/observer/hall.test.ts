import { expect, it, vi } from "vitest";
import type { Texture } from "three";
import { hall } from "./hall";

function texture() {
  return { dispose: vi.fn() } as unknown as Texture;
}

it("holds just the active hall except during a crossfade", async () => {
  const rain = texture(), morning = texture();
  const load = vi.fn().mockResolvedValueOnce(rain).mockResolvedValueOnce(morning);
  const scene = await hall("rain", null, load);
  expect(load.mock.calls).toEqual([["rain"]]);
  expect(scene.sample("rain", .1)).toEqual({ rain, morning: rain, sun: 0 });
  expect(scene.sample("morning", .1).sun).toBe(0);
  expect(scene.sample("morning", .1).sun).toBe(0);
  await Promise.resolve();
  expect(scene.sample("morning", .6)).toEqual({ rain, morning, sun: .5 });
  expect(rain.dispose).not.toHaveBeenCalled();
  expect(scene.sample("morning", .6)).toEqual({ rain: morning, morning, sun: 1 });
  expect(rain.dispose).toHaveBeenCalledOnce();
  expect(load).toHaveBeenCalledTimes(2);
  scene.dispose();
  expect(morning.dispose).toHaveBeenCalledOnce();
});

it("keeps the original image on reversal and frees a late load on shutdown", async () => {
  const rain = texture(), morning = texture(), late = texture();
  const load = vi.fn().mockResolvedValueOnce(morning).mockResolvedValueOnce(rain).mockResolvedValueOnce(late);
  const scene = await hall("morning", null, load);
  scene.sample("rain", .1);
  await Promise.resolve();
  expect(scene.sample("rain", .6).sun).toBe(.5);
  expect(scene.sample("morning", .6).sun).toBe(1);
  expect(rain.dispose).toHaveBeenCalledOnce();
  expect(morning.dispose).not.toHaveBeenCalled();
  scene.sample("rain", .1);
  scene.dispose();
  await Promise.resolve();
  expect(late.dispose).toHaveBeenCalledOnce();
  expect(morning.dispose).toHaveBeenCalledOnce();
});

it("keeps the previous hall on failure and retries only after a new selection", async () => {
  const rain = texture(), morning = texture();
  const load = vi.fn().mockResolvedValueOnce(rain).mockRejectedValueOnce(new Error("offline")).mockResolvedValueOnce(morning);
  const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
  const scene = await hall("rain", null, load);
  try {
    scene.sample("morning", .1);
    await Promise.resolve();
    expect(scene.sample("morning", .5)).toEqual({ rain, morning: rain, sun: 0 });
    expect(load).toHaveBeenCalledTimes(2);
    scene.sample("rain", .1);
    scene.sample("morning", .1);
    await Promise.resolve();
    expect(scene.sample("morning", 1.2).sun).toBe(1);
    expect(warn).toHaveBeenCalledOnce();
  } finally {
    warn.mockRestore();
    scene.dispose();
  }
});

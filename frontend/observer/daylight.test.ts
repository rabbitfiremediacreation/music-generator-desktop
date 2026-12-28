import { expect, it, vi } from "vitest";
import { daylight } from "./daylight";

it("keeps the surrounding color in sync with the hall when reversing the sky", () => {
  const style = { setProperty: vi.fn(), removeProperty: vi.fn() };
  const sample = daylight({ style, classList: { contains: () => true }, dataset: {} } as unknown as HTMLElement);
  expect(sample("rain", .1)).toBe(0);
  for (const mood of ["morning", "morning", "rain", "morning"] as const) {
    const value = sample(mood, .1);
    expect(style.setProperty).toHaveBeenLastCalledWith("--observer-sun", `${value * 100}%`);
    expect(value).toBeGreaterThan(0);
    expect(value).toBeLessThan(1);
  }
  expect(sample("morning", 1.2)).toBe(1);
  sample.dispose();
  expect(style.removeProperty).toHaveBeenCalledWith("--observer-sun");
});

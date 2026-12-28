// @vitest-environment happy-dom
import { afterEach, expect, it, vi } from "vitest";

afterEach(() => {
  vi.doUnmock("./assets");
  vi.resetModules();
  localStorage.clear();
});

it.each([[true, "observer"], [false, "cybertek"]] as const)("chooses the newest available theme with artwork %s", async (hasObserver, expected) => {
  vi.doMock("./assets", () => ({ hasObserver }));
  const { currentTheme, restoreTheme, releaseThemes } = await import("../desktop-theme");
  restoreTheme();
  expect(currentTheme()).toBe(expected);
  expect(releaseThemes.some(theme => theme.id === "observer")).toBe(hasObserver);
});

it("keeps a saved Observer preference intact if the artwork is removed", async () => {
  vi.doMock("./assets", () => ({ hasObserver: false }));
  localStorage.setItem("desktop_theme", "observer");
  const { currentTheme, restoreTheme } = await import("../desktop-theme");
  restoreTheme();
  expect(currentTheme()).toBe("classic");
  expect(localStorage.getItem("desktop_theme")).toBe("observer");
});

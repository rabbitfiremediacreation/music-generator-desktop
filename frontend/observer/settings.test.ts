// @vitest-environment happy-dom
import { beforeEach, expect, it } from "vitest";
import { currentObserver, restoreObserver, updateObserver } from "./settings";

beforeEach(() => {
  localStorage.clear();
  restoreObserver();
});

it("starts in rain with a balanced view and restores each setting", () => {
  expect(currentObserver()).toEqual({ mood: "rain", motion: "alive", glass: "balanced" });
  updateObserver({ mood: "morning", glass: "clear" });
  updateObserver({ motion: "still" });
  restoreObserver();
  expect(currentObserver()).toEqual({ mood: "morning", motion: "still", glass: "clear" });
  expect(document.documentElement.dataset.observerGlass).toBe("clear");
  expect(document.documentElement.dataset.observerMood).toBe("morning");
});

it("keeps valid preferences when another one cannot be restored", () => {
  localStorage.setItem("desktop_observer", '{"mood":"morning","motion":"eerie","glass":"broken"}');
  restoreObserver();
  expect(currentObserver()).toEqual({ mood: "morning", motion: "alive", glass: "balanced" });
});

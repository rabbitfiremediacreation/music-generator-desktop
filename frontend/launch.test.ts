// @vitest-environment happy-dom
import { hasObserver } from "./observer/assets";
import { beforeEach, expect, it, vi } from "vitest";
const mocks = vi.hoisted(() => ({ invoke: vi.fn(), start: vi.fn(), loaded: vi.fn(), loadFailure: false }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke }));
vi.mock("./main", () => { mocks.loaded(); if (mocks.loadFailure) throw new Error("module failed"); return { startApp: mocks.start }; });
beforeEach(() => { vi.resetModules(); vi.resetAllMocks(); localStorage.clear(); document.documentElement.removeAttribute("style"); delete document.documentElement.dataset.theme; mocks.loadFailure = false; mocks.invoke.mockImplementation(async name=>name==="startup_status"?{attempt:2}:true); });

it("does not import or initialize the UI when startup is disallowed", async () => {
  mocks.invoke.mockImplementation(async name=>name==="startup_status"?{attempt:2}:false);
  await import("./launch"); await vi.dynamicImportSettled();
  expect(mocks.loaded).not.toHaveBeenCalled(); expect(mocks.start).not.toHaveBeenCalled();
});
it("initializes the UI after startup permission", async () => {
  await import("./launch"); await vi.dynamicImportSettled();
  expect(mocks.start).toHaveBeenCalledOnce();
});
it.each([["lofi", "lofi"], ["fairy-forest", "fairy-forest"], ["cybertek", "cybertek"], ["unavailable-theme", "classic"], ["custom-image", "classic"]])(
  "uses theme preference %s as %s before initializing the desktop",
  async (saved, expected) => {
    if (saved !== null) localStorage.setItem("desktop_theme", saved);
    mocks.loaded.mockImplementationOnce(() => expect(document.documentElement.dataset.theme).toBe(expected));
    await import("./launch"); await vi.dynamicImportSettled();
    expect(mocks.start).toHaveBeenCalledOnce();
  },
);
it("starts a new installation with the release theme and keeps it on the next launch", async () => {
  await import("./launch"); await vi.dynamicImportSettled();
  expect(document.documentElement.dataset.theme).toBe(hasObserver ? "observer" : "cybertek");
  localStorage.setItem("volume", "1");
  vi.resetModules();
  await import("./launch"); await vi.dynamicImportSettled();
  expect(document.documentElement.dataset.theme).toBe(hasObserver ? "observer" : "cybertek");
});
it("keeps Classic for an existing installation that never chose a theme", async () => {
  localStorage.setItem("volume", "1");
  await import("./launch"); await vi.dynamicImportSettled();
  expect(document.documentElement.dataset.theme).toBe("classic");
  expect(localStorage.getItem("desktop_theme")).toBeNull();
});
it.each([[null, "0.76"], ["100", "0.85"], ["invalid", "0.76"]] as const)(
  "restores the custom background and applies the saved balance %s before initializing the desktop",
  async (balance, shade) => {
    localStorage.setItem("desktop_theme", "custom-image");
    if (balance !== null) localStorage.setItem("desktop_theme_image_balance", balance);
    localStorage.setItem("desktop_theme_image", JSON.stringify({
      name: "Autumn.jpg", dataUrl: "data:image/jpeg;base64,/9g=",
      colors: { base: [240, 80, 40], primary: [240, 80, 40], secondary: [20, 90, 190] },
    }));
    mocks.loaded.mockImplementationOnce(() => {
      const root = document.documentElement;
      expect(root.dataset.theme).toBe("custom-image");
      expect(root.style.getPropertyValue("--image-theme-wallpaper")).toContain("/9g=");
      expect(root.style.getPropertyValue("--image-theme-accent")).toMatch(/^#[0-9a-f]{6}$/);
      expect(root.style.getPropertyValue("--image-theme-scrim")).toContain(`/ ${shade}`);
    });
    await import("./launch"); await vi.dynamicImportSettled();
    expect(mocks.start).toHaveBeenCalledOnce();
  },
);
it("restores the title bar design before initializing the desktop", async () => {
  localStorage.setItem("desktop_titlebar_design", "dev");
  const { currentTitlebarDesign } = await import("./titlebar-design");
  mocks.loaded.mockImplementationOnce(() => expect(currentTitlebarDesign()).toBe("dev"));
  await import("./launch");
  await vi.dynamicImportSettled();
  expect(mocks.start).toHaveBeenCalledOnce();
});
it("reports a failed UI initialization without depending on static screen elements", async () => {
  mocks.start.mockImplementationOnce(() => { throw new Error("module failed"); }); document.body.innerHTML = '<div id="root"></div>';
  await import("./launch"); await vi.dynamicImportSettled();
  expect(mocks.invoke).toHaveBeenCalledWith("startup_error", { attempt:2,error: "module failed" });
});

it("reports a failed webview reload as a runtime error once the native app is ready", async () => {
  mocks.invoke.mockImplementation(async name => name === "startup_status" ? { attempt: 2, phase: "ready" } : true);
  mocks.start.mockImplementationOnce(() => { throw new Error("Reload failed"); });
  await import("./launch"); await vi.dynamicImportSettled();
  expect(mocks.start).toHaveBeenCalledWith(2, true);
  expect(mocks.invoke).toHaveBeenCalledWith("runtime_error", { area: "workspace", error: "Reload failed" });
  expect(mocks.invoke).not.toHaveBeenCalledWith("startup_error", expect.anything());
});

it("ignores an expired startup attempt and contains reporting failures", async () => {
  mocks.invoke.mockImplementation(async name => { if(name === "startup_status")return {attempt:2}; throw "startup_attempt_expired"; });
  await import("./launch"); await vi.dynamicImportSettled();
  expect(mocks.invoke).not.toHaveBeenCalledWith("startup_error", expect.anything());
  vi.resetModules(); mocks.invoke.mockImplementation(async name => {if(name === "startup_status")return {attempt:3};throw "transport unavailable";});
  await import("./launch"); await vi.dynamicImportSettled();
  expect(mocks.invoke).toHaveBeenCalledWith("startup_error", {attempt:3,error:"transport unavailable"});
});

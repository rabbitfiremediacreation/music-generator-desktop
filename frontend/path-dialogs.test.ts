// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
const mocks = vi.hoisted(() => ({ invoke: vi.fn(), webviewDialog: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: vi.fn() }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: mocks.webviewDialog, save: mocks.webviewDialog }));
vi.mock("./i18n.js", () => ({ t: (key: string) => key }));

let picked: (string | null)[];
const picker = (dialog: Record<string, unknown>) => ["pick_folder", { dialog: { current: null, remembered: null, persist: false, ...dialog } }];
beforeEach(() => {
  vi.resetModules(); vi.resetAllMocks(); localStorage.clear(); picked = [];
  mocks.invoke.mockImplementation(async (command, args) => {
    if (command === "dialog_directory") return args.current || args.remembered || "/home/test";
    if (command === "pick_folder") return picked.shift() ?? null;
  });
});
afterEach(() => { vi.restoreAllMocks(); });

it("selects folders through the backend dialog so the webview never names an authorized folder", async () => {
  const dialogs = await import("./path-dialogs");
  picked = ["/source"];
  expect(await dialogs.pickFolder("import_root")).toBe("/source");
  expect(mocks.invoke.mock.calls).toEqual([picker({ title: "dialog_import_root" })]);
  expect(mocks.webviewDialog).not.toHaveBeenCalled();
});

it("reports backend dialog failures with their translatable key and preserves history", async () => {
  const dialogs = await import("./path-dialogs");
  mocks.invoke.mockRejectedValueOnce("path_access");
  await expect(dialogs.pickFolder("models", "", true)).rejects.toThrow("path_access");
  expect(localStorage.getItem("dialog-folders:v1")).toBeNull();
});

it("still opens native dialogs with damaged or inaccessible preference storage", async () => {
  const dialogs = await import("./path-dialogs");
  localStorage.setItem("dialog-folders:v1", "{bad json");
  picked = ["/source", "/songs"];
  expect(await dialogs.pickFolder("import_root")).toBe("/source");
  vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => { throw new Error("denied"); });
  vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => { throw new Error("denied"); });
  expect(await dialogs.pickFolder("songs")).toBe("/songs");
});

it("remembers separate folder purposes across reloads and gives edited fields priority", async () => {
  let dialogs = await import("./path-dialogs");
  localStorage.setItem("dialog-folders:v1", JSON.stringify({ export_audio: "/legacy/audio" }));
  picked = ["/web/models"];
  expect(await dialogs.pickFolder("models", "", true)).toBe("/web/models");
  expect(mocks.invoke).toHaveBeenLastCalledWith(...picker({ title: "dialog_models", persist: true }));
  vi.resetModules(); dialogs = await import("./path-dialogs");
  await dialogs.pickFolder("songs");
  expect(mocks.invoke).toHaveBeenLastCalledWith(...picker({ title: "dialog_songs" }));
  await dialogs.pickFolder("models");
  expect(mocks.invoke).toHaveBeenLastCalledWith(...picker({ title: "dialog_models", remembered: "/web/models" }));
  await dialogs.pickFolder("models", "  /new/models  ");
  expect(mocks.invoke).toHaveBeenLastCalledWith(...picker({ title: "dialog_models", current: "/new/models", remembered: "/web/models" }));
  expect(await dialogs.dialogDirectory("audio_import")).toBe("/home/test");
  expect(mocks.invoke).toHaveBeenLastCalledWith("dialog_directory", { current: null, remembered: null });
});

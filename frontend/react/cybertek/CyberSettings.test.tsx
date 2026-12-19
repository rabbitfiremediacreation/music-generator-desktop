// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { currentCyberSettings, defaultCyberSettings, restoreCyberSettings, updateCyberSettings } from "../../cybertek/settings";
import { setLang, t } from "../../i18n.js";
import { I18nProvider } from "../i18n";
import { CyberSettings } from "./CyberSettings";

const view = () => render(<I18nProvider><CyberSettings/></I18nProvider>);

beforeEach(() => { localStorage.clear(); setLang("en"); restoreCyberSettings(); });
afterEach(() => { cleanup(); vi.restoreAllMocks(); });

it("applies palette, scene, character, effects, strength and motion at once", () => {
  view();
  fireEvent.click(screen.getByRole("radio", { name: "Redline" }));
  fireEvent.click(screen.getByRole("radio", { name: "Speaker wall" }));
  fireEvent.change(screen.getByRole("combobox", { name: "Change scene" }), { target: { value: "song" } });
  fireEvent.click(screen.getByRole("radio", { name: "Bassist" }));
  fireEvent.change(screen.getByRole("combobox", { name: "Change character" }), { target: { value: "minute" } });
  fireEvent.click(screen.getByRole("switch", { name: "Light beams" }));
  fireEvent.click(screen.getByRole("switch", { name: "Fog" }));
  fireEvent.change(screen.getByRole("slider", { name: /Effect strength/ }), { target: { value: "85" } });
  fireEvent.change(screen.getByRole("combobox", { name: "Motion" }), { target: { value: "calm" } });
  expect(currentCyberSettings()).toEqual({
    palette: "redline", colorRotation: "song", scene: "soundwall", sceneRotation: "song", character: "bassist", rotation: "minute", motion: "calm", intensity: 85, glass: defaultCyberSettings.glass,
    effects: ["rain", "traffic", "beams", "flicker", "glitch", "music"],
  });
});

it("offers the color change only for palettes with four colors", () => {
  updateCyberSettings({ palette: "neon" });
  view();
  expect(screen.queryByRole("combobox", { name: "Change colors" })).toBeNull();
  fireEvent.click(screen.getByRole("radio", { name: "Arctic" }));
  fireEvent.change(screen.getByRole("combobox", { name: "Change colors" }), { target: { value: "minute" } });
  expect(currentCyberSettings()).toMatchObject({ palette: "quad-arctic", colorRotation: "minute" });
});

it("returns to the defaults", () => {
  updateCyberSettings({ palette: "ice", effects: [], intensity: 0 });
  view();
  fireEvent.click(screen.getByRole("button", { name: t("cyber_reset") }));
  expect(currentCyberSettings()).toEqual(defaultCyberSettings);
  expect(screen.getByRole<HTMLInputElement>("radio", { name: "Prism" }).checked).toBe(true);
});

it("locks the motion to a still image when the system reduces motion", () => {
  vi.spyOn(window, "matchMedia").mockReturnValue({ matches: true, addEventListener: vi.fn(), removeEventListener: vi.fn() } as unknown as MediaQueryList);
  view();
  const motion = screen.getByRole<HTMLSelectElement>("combobox", { name: "Motion" });
  expect(motion.value).toBe("off");
  expect(motion.disabled).toBe(true);
  expect(currentCyberSettings().motion).toBe("full");
});

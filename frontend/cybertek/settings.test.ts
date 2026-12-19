// @vitest-environment happy-dom
import { beforeEach, expect, it, vi } from "vitest";
import { subscribeTheme } from "../desktop-theme";
import {
  currentCyberSettings, cyberEffects, defaultCyberSettings, nextColorTurn, restoreCyberSettings, showColorTurn,
  shuffleCyberSettings, toggleCyberEffect, updateCyberSettings,
} from "./settings";

const storageKey = "desktop_theme_cybertek";
const root = document.documentElement;

beforeEach(() => { localStorage.clear(); restoreCyberSettings(); });

it("exposes the settings to the stylesheet and restores them after a restart", () => {
  updateCyberSettings({ palette: "quad-ember", colorRotation: "minute", scene: "soundwall", sceneRotation: "song", character: "samurai", rotation: "minute", motion: "calm", effects: ["rain", "glitch"], glass: 70 });
  expect(root.dataset).toMatchObject({ cyberPalette: "quad-ember", cyberScene: "soundwall", cyberMotion: "calm", cyberEffects: "rain glitch" });
  expect(root.style.getPropertyValue("--cyber-glass")).toBe("70%");
  const saved = localStorage.getItem(storageKey)!;
  updateCyberSettings(defaultCyberSettings);
  localStorage.setItem(storageKey, saved);
  restoreCyberSettings();
  expect(currentCyberSettings()).toMatchObject({ palette: "quad-ember", colorRotation: "minute", scene: "soundwall", sceneRotation: "song", character: "samurai", rotation: "minute", motion: "calm", glass: 70 });
});

it.each([
  ["broken JSON", "{"],
  ["unknown values", '{"palette":"beige","colorRotation":1,"scene":"beach","sceneRotation":"often","character":"unicorn","rotation":"hourly","motion":7,"effects":"rain","intensity":"high","glass":null}'],
])("falls back to the defaults for %s", (_, saved) => {
  localStorage.setItem(storageKey, saved);
  restoreCyberSettings();
  expect(currentCyberSettings()).toEqual(defaultCyberSettings);
});

it("keeps known effects and limits percentages of a saved look", () => {
  localStorage.setItem(storageKey, '{"effects":["glitch","confetti","rain"],"intensity":400,"glass":-3}');
  restoreCyberSettings();
  expect(currentCyberSettings()).toMatchObject({ effects: ["rain", "glitch"], intensity: 100, glass: 0 });
});

it("toggles a single effect", () => {
  toggleCyberEffect("rain", false);
  expect(currentCyberSettings().effects).toEqual(defaultCyberSettings.effects.filter(effect => effect !== "rain"));
  toggleCyberEffect("rain", true);
  expect(currentCyberSettings().effects).toEqual(defaultCyberSettings.effects);
});

it("repaints the waveforms only when the palette changes", () => {
  const repaint = vi.fn();
  const stop = subscribeTheme(repaint);
  updateCyberSettings({ scene: "grid" });
  expect(repaint).not.toHaveBeenCalled();
  updateCyberSettings({ palette: "ice" });
  expect(repaint).toHaveBeenCalledOnce();
  stop();
});

it("repaints once when the colors swap places", () => {
  showColorTurn(0);
  const repaint = vi.fn();
  const stop = subscribeTheme(repaint);
  showColorTurn(nextColorTurn(3));
  expect(repaint).not.toHaveBeenCalled();
  showColorTurn(nextColorTurn(0));
  expect(root.dataset.cyberTurn).toBe("1");
  expect(repaint).toHaveBeenCalledOnce();
  stop();
});

it("shuffles to another palette and scene without touching motion and transparency", () => {
  updateCyberSettings({ motion: "calm", glass: 10 });
  shuffleCyberSettings(() => 0);
  expect(currentCyberSettings()).toEqual({ palette: "quad-volt", colorRotation: "song", scene: "market", sceneRotation: "off", character: "none", rotation: "song", motion: "calm", glass: 10, effects: cyberEffects, intensity: 40 });
});

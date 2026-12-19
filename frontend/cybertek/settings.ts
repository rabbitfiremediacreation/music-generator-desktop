import { refreshThemeColors } from "../desktop-theme";

/** Four colors at once, which can swap places. */
export const quadPalettes = [
  { id: "quad-prism", name: "Prism" },
  { id: "quad-volt", name: "Volt" },
  { id: "quad-ember", name: "Ember" },
  { id: "quad-arctic", name: "Arctic" },
  { id: "quad-circuit", name: "Circuit" },
] as const;
export const duoPalettes = [
  { id: "neon", name: "Neon" },
  { id: "acid", name: "Acid" },
  { id: "toxic", name: "Toxic" },
  { id: "ice", name: "Ice" },
  { id: "redline", name: "Redline" },
] as const;
const cyberPalettes = [...quadPalettes, ...duoPalettes];
export const cyberScenes = ["skyline", "market", "station", "soundwall", "loft", "grid", "drive", "sea"] as const;
export const cyberRotations = ["off", "song", "minute"] as const;
export const cyberEffects = ["rain", "fog", "traffic", "beams", "flicker", "glitch", "scanlines", "music"] as const;
export const cyberCharacters = ["none", "netrunner", "dj", "singer", "bassist", "samurai"] as const;
export const cyberMotions = ["off", "calm", "full"] as const;

export type CyberPalette = typeof cyberPalettes[number]["id"];
export type CyberScene = typeof cyberScenes[number];
export type CyberCharacter = typeof cyberCharacters[number];
export type CyberRotation = typeof cyberRotations[number];
export type CyberEffect = typeof cyberEffects[number];
export type CyberMotion = typeof cyberMotions[number];

export interface CyberSettings {
  readonly palette: CyberPalette;
  /** When the colors of a palette with four colors swap places. */
  readonly colorRotation: CyberRotation;
  readonly scene: CyberScene;
  /** When the next scene takes over. */
  readonly sceneRotation: CyberRotation;
  readonly character: CyberCharacter;
  /** When the next character of the cast takes over. */
  readonly rotation: CyberRotation;
  readonly motion: CyberMotion;
  readonly effects: readonly CyberEffect[];
  /** Strength of all scene effects in percent. */
  readonly intensity: number;
  /** Transparency of the panels in percent. */
  readonly glass: number;
}

export const defaultCyberSettings: CyberSettings = {
  palette: "quad-prism", colorRotation: "song", scene: "skyline", sceneRotation: "off", character: "dj", rotation: "song", motion: "full",
  effects: ["rain", "fog", "traffic", "flicker", "glitch", "music"],
  intensity: 60, glass: 40,
};

const storageKey = "desktop_theme_cybertek";
const paletteIds = cyberPalettes.map(palette => palette.id);
const listeners = new Set<() => void>();
let current = defaultCyberSettings;

function oneOf<T extends string>(options: readonly T[], value: unknown, fallback: T): T {
  return options.find(option => option === value) ?? fallback;
}

function percent(value: unknown, fallback: number): number {
  return typeof value === "number" && Number.isFinite(value) ? Math.round(Math.min(100, Math.max(0, value))) : fallback;
}

/** Replace every missing or unknown value with its default. */
function parseCyberSettings(json: string | null): CyberSettings {
  const saved = (JSON.parse(json ?? "null") ?? {}) as Partial<Record<keyof CyberSettings, unknown>>;
  const effects = saved.effects;
  return {
    palette: oneOf(paletteIds, saved.palette, defaultCyberSettings.palette),
    colorRotation: oneOf(cyberRotations, saved.colorRotation, defaultCyberSettings.colorRotation),
    scene: oneOf(cyberScenes, saved.scene, defaultCyberSettings.scene),
    sceneRotation: oneOf(cyberRotations, saved.sceneRotation, defaultCyberSettings.sceneRotation),
    character: oneOf(cyberCharacters, saved.character, defaultCyberSettings.character),
    rotation: oneOf(cyberRotations, saved.rotation, defaultCyberSettings.rotation),
    motion: oneOf(cyberMotions, saved.motion, defaultCyberSettings.motion),
    effects: Array.isArray(effects) ? cyberEffects.filter(effect => effects.includes(effect)) : defaultCyberSettings.effects,
    intensity: percent(saved.intensity, defaultCyberSettings.intensity),
    glass: percent(saved.glass, defaultCyberSettings.glass),
  };
}

/** Expose the settings to the theme's stylesheet, then repaint everything that copied theme colors. */
function applyCyberSettings(next: CyberSettings): void {
  const paletteChanged = next.palette !== current.palette;
  current = next;
  const root = document.documentElement;
  root.dataset.cyberPalette = next.palette;
  root.dataset.cyberScene = next.scene;
  root.dataset.cyberMotion = next.motion;
  root.dataset.cyberEffects = next.effects.join(" ");
  root.style.setProperty("--cyber-glass", `${next.glass}%`);
  listeners.forEach(listener => listener());
  if (paletteChanged) refreshThemeColors();
}

export function currentCyberSettings(): CyberSettings {
  return current;
}

export function restoreCyberSettings(): void {
  let saved = defaultCyberSettings;
  try { saved = parseCyberSettings(localStorage.getItem(storageKey)); }
  catch { /* Use the defaults when preferences cannot be read. */ }
  applyCyberSettings(saved);
}

export function updateCyberSettings(changes: Partial<CyberSettings>): void {
  applyCyberSettings({ ...current, ...changes });
  try { localStorage.setItem(storageKey, JSON.stringify(current)); }
  catch { /* Keep the settings for this session. */ }
}

export function toggleCyberEffect(effect: CyberEffect, enabled: boolean): void {
  updateCyberSettings({ effects: cyberEffects.filter(id => id === effect ? enabled : current.effects.includes(id)) });
}

export function hasFourColors(palette: CyberPalette): boolean {
  return quadPalettes.some(({ id }) => id === palette);
}

/** Four colors return to their first places after four turns. */
export function nextColorTurn(turn: number): number {
  return (turn + 1) % 4;
}

/** Give the four colors their places for this turn, in the interface and in the scene. */
export function showColorTurn(turn: number): void {
  const { dataset } = document.documentElement;
  if (dataset.cyberTurn === String(turn)) return;
  dataset.cyberTurn = String(turn);
  refreshThemeColors();
}

function nextOf<T>(options: readonly T[], value: T): T {
  return options[(options.indexOf(value) + 1) % options.length];
}

export function nextScene(scene: CyberScene): CyberScene {
  return nextOf(cyberScenes, scene);
}

/** The cast takes turns in a fixed order. An empty stage stays empty. */
export function nextCharacter(character: CyberCharacter): CyberCharacter {
  return character === "none" ? character : nextOf(cyberCharacters.filter(id => id !== "none"), character);
}

function pick<T>(options: readonly T[], random: () => number): T {
  return options[Math.floor(random() * options.length)];
}

/** Draw a new look. Motion, rotations and panel transparency stay, because they are about comfort and not about style. */
export function shuffleCyberSettings(random: () => number = Math.random): void {
  updateCyberSettings({
    palette: pick(paletteIds.filter(id => id !== current.palette), random),
    scene: pick(cyberScenes.filter(id => id !== current.scene), random),
    character: pick(cyberCharacters.filter(id => id !== current.character), random),
    effects: cyberEffects.filter(() => random() < .6),
    intensity: 40 + Math.round(random() * 50),
  });
}

export function subscribeCyberSettings(listener: () => void): () => void {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

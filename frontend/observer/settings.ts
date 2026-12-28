import { refreshThemeColors } from "../desktop-theme";

export const choices = {
  mood: ["rain", "morning"],
  glass: ["dense", "balanced", "clear"],
  motion: ["still", "alive"],
} as const;
type Settings = { [K in keyof typeof choices]: typeof choices[K][number] };
const defaults: Settings = { mood: "rain", glass: "balanced", motion: "alive" };
const key = "desktop_observer";
let settings = defaults;

export const currentObserver = () => settings;

function apply(next: Partial<Settings>) {
  settings = {
    mood: next.mood && choices.mood.includes(next.mood) ? next.mood : defaults.mood,
    glass: next.glass && choices.glass.includes(next.glass) ? next.glass : defaults.glass,
    motion: next.motion && choices.motion.includes(next.motion) ? next.motion : defaults.motion,
  };
  document.documentElement.dataset.observerMood = settings.mood;
  document.documentElement.dataset.observerGlass = settings.glass;
  refreshThemeColors();
}

export function restoreObserver() {
  let saved;
  try { saved = JSON.parse(localStorage.getItem(key) ?? "{}"); }
  catch { saved = defaults; }
  apply(saved ?? defaults);
}

export function updateObserver(change: Partial<Settings>) {
  apply({ ...settings, ...change });
  try { localStorage.setItem(key, JSON.stringify(settings)); }
  catch { return; }
}

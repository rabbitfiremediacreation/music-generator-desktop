import { hasObserver } from "./observer/assets";
import { desktopBranding } from "./build-branding";
import { defaultImageThemeBalance, imageThemePalette, imageThemeRoles, normalizeImageThemeBalance } from "./image-theme-palette";
import { analyzeSavedThemeImage, parseThemeImage, type ThemeImage } from "./theme-image";

/** Newest first. New installations start with the first one. */
export const releaseThemes = [
  ...hasObserver ? [{ id: "observer", name: "The Observer", version: "0.6.0" } as const] : [],
  { id: "cybertek", name: "CyberTek", version: "0.5.0" },
  { id: "fairy-forest", name: "Feenwald", version: "0.3.0" },
] as const;

export const standardThemes = [
  { id: "custom-image", name: "settings_theme_image" },
  { id: "classic", name: "Classic" },
  { id: "light", name: "Light" },
  { id: "dark", name: "Dark" },
  { id: "pink", name: "Pink" },
  { id: "green", name: "Green" },
  { id: "triphop", name: "Triphop" },
  { id: "techno-bunker", name: "Techno Bunker" },
  { id: "lofi", name: "Lofi" },
  { id: "dev", name: "Dev" },
  { id: "nightly", name: "Nightly" },
] as const;

const desktopThemes = [...releaseThemes, ...standardThemes];

export type DesktopTheme = typeof desktopThemes[number]["id"];

const storageKey = "desktop_theme";
const imageStorageKey = "desktop_theme_image";
const imageBalanceStorageKey = "desktop_theme_image_balance";
const defaultTheme: DesktopTheme = desktopBranding?.id ?? "classic";
const listeners = new Set<() => void>();
let themeImage: ThemeImage | null = null;
let imageBalance = defaultImageThemeBalance;

function validTheme(value: string | null | undefined): DesktopTheme {
  return desktopThemes.find(theme => theme.id === value)?.id ?? defaultTheme;
}

export function currentTheme(): DesktopTheme {
  return validTheme(document.documentElement.dataset.theme);
}

export function currentThemeImage(): ThemeImage | null {
  return themeImage;
}

export function currentThemeImageBalance(): number {
  return imageBalance;
}

function applyTheme(theme: DesktopTheme, image = themeImage, balance = imageBalance): void {
  const root = document.documentElement;
  const imageChanged = image !== themeImage;
  const paletteChanged = imageChanged || balance !== imageBalance;
  if (root.dataset.theme === theme && !paletteChanged) return;
  if (paletteChanged) {
    const palette = image && imageThemePalette(image.colors, balance);
    for (const role of imageThemeRoles) {
      const property = `--image-theme-${role}`;
      if (palette) root.style.setProperty(property, palette[role]);
      else root.style.removeProperty(property);
    }
    imageBalance = balance;
  }
  if (image?.dataUrl !== themeImage?.dataUrl) {
    if (image) root.style.setProperty("--image-theme-wallpaper", `url("${image.dataUrl}")`);
    else root.style.removeProperty("--image-theme-wallpaper");
  }
  themeImage = image;
  if (root.dataset.theme !== theme) root.dataset.theme = theme;
  refreshThemeColors();
}

async function refreshSavedImageColors(image: ThemeImage): Promise<void> {
  const analyzed = await analyzeSavedThemeImage(image).catch(() => null);
  if (!analyzed || themeImage !== image) return;
  try { localStorage.setItem(imageStorageKey, JSON.stringify(analyzed)); }
  catch { /* Use the updated colors for this session. */ }
  applyTheme(currentTheme(), analyzed);
}

/**
 * Start new installations with the newest release theme. Since 0.1.0 the player has saved its volume on every launch,
 * so a missing volume means that nobody has used the app yet. Everyone else keeps the theme they know.
 */
function welcomeNewInstallation(): void {
  if (desktopBranding || localStorage.getItem(storageKey) !== null || localStorage.getItem("volume") !== null) return;
  localStorage.setItem(storageKey, releaseThemes[0].id);
}

export function restoreTheme(): void {
  let theme = defaultTheme;
  let image: ThemeImage | null = null;
  let balance = defaultImageThemeBalance;
  try {
    welcomeNewInstallation();
    theme = validTheme(localStorage.getItem(storageKey));
  }
  catch { /* Use the build's default theme when preferences cannot be read. */ }
  try { image = parseThemeImage(localStorage.getItem(imageStorageKey)); }
  catch { /* Ignore a missing or unreadable wallpaper preference. */ }
  try {
    const saved = localStorage.getItem(imageBalanceStorageKey);
    if (saved?.trim()) balance = normalizeImageThemeBalance(Number(saved));
  }
  catch { /* Use the default balance when preferences cannot be read. */ }
  applyTheme(theme === "custom-image" && !image ? defaultTheme : theme, image, balance);
  if (image && !image.swatches) void refreshSavedImageColors(image);
}

function saveTheme(theme: DesktopTheme): void {
  try { localStorage.setItem(storageKey, theme); }
  catch { /* Keep the selection for this session. */ }
}

export function setTheme(theme: DesktopTheme): void {
  if (theme === "custom-image" && !themeImage) return;
  applyTheme(theme);
  saveTheme(theme);
}

export function setThemeImageBalance(value: number): void {
  const balance = normalizeImageThemeBalance(value);
  if (balance === imageBalance) return;
  applyTheme(currentTheme(), themeImage, balance);
  try { localStorage.setItem(imageBalanceStorageKey, String(balance)); }
  catch { /* Keep the balance for this session. */ }
}

/** Commit both preferences before changing the visible theme. */
export function setThemeImage(image: ThemeImage): void {
  const previousTheme = localStorage.getItem(storageKey);
  localStorage.setItem(storageKey, "custom-image");
  try { localStorage.setItem(imageStorageKey, JSON.stringify(image)); }
  catch (error) {
    if (previousTheme === null) localStorage.removeItem(storageKey);
    else localStorage.setItem(storageKey, previousTheme);
    throw error;
  }
  applyTheme("custom-image", image);
}

export function removeThemeImage(): void {
  localStorage.removeItem(imageStorageKey);
  const removingActiveTheme = currentTheme() === "custom-image";
  applyTheme(removingActiveTheme ? defaultTheme : currentTheme(), null);
  if (removingActiveTheme) saveTheme(defaultTheme);
}

/** Tell subscribers that the colors of the current theme changed. */
export function refreshThemeColors(): void {
  listeners.forEach(listener => listener());
}

export function subscribeTheme(listener: () => void): () => void {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

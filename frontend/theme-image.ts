import { analyzeImageColors, type ImageColors, type ImageColorSwatch } from "./image-theme-colors";
import { imageThemePalette } from "./image-theme-palette";

export type ThemeImage = { name: string; dataUrl: string; colors: ImageColors; swatches?: readonly ImageColorSwatch[] };

export const themeImageMaxBytes = 32 * 1024 ** 2;
export const themeImageAccept = "image/jpeg,image/png,image/webp,.jpg,.jpeg,.png,.webp";
const maxDataUrlLength = 2 * 1024 ** 2;

function drawImage(image: ImageBitmap | HTMLImageElement, maxEdge: number, fill?: string) {
  const scale = Math.min(1, maxEdge / Math.max(image.width, image.height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(image.width * scale));
  canvas.height = Math.max(1, Math.round(image.height * scale));
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("Could not create image canvas");
  if (fill) {
    ctx.fillStyle = fill;
    ctx.fillRect(0, 0, canvas.width, canvas.height);
  }
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(image, 0, 0, canvas.width, canvas.height);
  return { canvas, ctx };
}

function isImageDataUrl(value: unknown): value is string {
  return typeof value === "string" && value.length <= maxDataUrlLength && /^data:image\/jpeg;base64,[a-zA-Z0-9+/]+={0,2}$/.test(value);
}

function sampleColors(image: ImageBitmap | HTMLImageElement) {
  const { canvas, ctx } = drawImage(image, 192);
  const analysis = analyzeImageColors(ctx.getImageData(0, 0, canvas.width, canvas.height).data);
  if (!analysis) throw new Error("Theme image contains no visible pixels");
  return analysis;
}

/** Sample the original colors and save a bounded JPEG copy for the local theme preference. */
export async function prepareThemeImage(file: File): Promise<ThemeImage> {
  const allowedType = ["image/jpeg", "image/png", "image/webp"].includes(file.type) || /\.(jpe?g|png|webp)$/i.test(file.name);
  if (!file.size || file.size > themeImageMaxBytes || !allowedType) throw new Error("Invalid theme image file");

  const bitmap = await createImageBitmap(file);
  try {
    const analysis = sampleColors(bitmap);
    const { bg } = imageThemePalette(analysis.colors);
    for (const maxEdge of [2560, 1600]) {
      const { canvas: background } = drawImage(bitmap, maxEdge, bg);
      const dataUrl = background.toDataURL("image/jpeg", .84);
      if (isImageDataUrl(dataUrl)) return { name: file.name, dataUrl, ...analysis };
    }
    throw new Error("Could not encode theme image");
  } finally {
    bitmap.close();
  }
}

/** Recover the full palette for a saved image imported before swatches were recorded. */
export async function analyzeSavedThemeImage(saved: ThemeImage): Promise<ThemeImage> {
  const image = new Image();
  image.src = saved.dataUrl;
  await image.decode();
  return { ...saved, ...sampleColors(image) };
}

function isRgb(value: unknown): boolean {
  return Array.isArray(value) && value.length === 3 && value.every(channel => Number.isInteger(channel) && channel >= 0 && channel <= 255);
}

function isSwatchList(value: unknown): value is ImageColorSwatch[] {
  return Array.isArray(value) && value.length >= 1 && value.length <= 6 &&
    value.every(item => item && isRgb(item.color) && Number.isFinite(item.share) && item.share > 0 && item.share <= 1);
}

export function parseThemeImage(raw: string | null): ThemeImage | null {
  if (!raw) return null;
  const image: Partial<ThemeImage> | null = JSON.parse(raw);
  if (!image || typeof image.name !== "string" || !isImageDataUrl(image.dataUrl)) return null;
  const colors = image.colors;
  if (!colors || !isRgb(colors.base) || !isRgb(colors.primary) || !isRgb(colors.secondary)) return null;
  const swatches = isSwatchList(image.swatches) ? image.swatches : undefined;
  return { name: image.name, dataUrl: image.dataUrl, colors, swatches };
}

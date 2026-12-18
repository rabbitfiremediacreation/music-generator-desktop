export const MAX_FRAMES = 5;
export const ACCEPT_IMAGES = "image/jpeg,image/png,image/webp";
const prefix = "data:image/jpeg;base64,";

/** Normalize orientation, composite transparency and drop metadata before crossing IPC. */
export async function prepareFrame(file: File): Promise<string> {
  if (!ACCEPT_IMAGES.split(",").includes(file.type)) throw new Error("vision_invalid_frame");
  const image = await createImageBitmap(file);
  try {
    const canvas = document.createElement("canvas");
    const scale = Math.min(1, 512 / Math.max(image.width, image.height));
    canvas.width = Math.round(image.width * scale);
    canvas.height = Math.round(image.height * scale);
    const context = canvas.getContext("2d");
    if (!context || Math.min(canvas.width, canvas.height) < 16) throw new Error("vision_invalid_frame");
    context.fillStyle = "black";
    context.fillRect(0, 0, canvas.width, canvas.height);
    context.drawImage(image, 0, 0, canvas.width, canvas.height);
    for (const quality of [0.85, 0.7, 0.5, 0.3]) {
      const data = canvas.toDataURL("image/jpeg", quality);
      const size = data.length - prefix.length;
      if (data.startsWith(prefix) && size >= 4 && size <= 128 * 1024) return data.slice(prefix.length);
    }
    throw new Error("vision_invalid_frame");
  } finally {
    image.close();
  }
}

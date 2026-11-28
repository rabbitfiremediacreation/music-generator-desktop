import { useEffect, useRef } from "react";
import type { StemSpectrogram } from "../../stems";

/** Paint a backend spectrogram image (one level byte per pixel) at its native resolution. */
export function SpectralCanvas({ image, label }: { image: StemSpectrogram; label: string }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const context = canvas.current?.getContext("2d");
    if (!context) return;
    const pixels = context.createImageData(image.width, image.height);
    image.levels.forEach((level, index) => {
      const amount = level / 255;
      const bright = amount ** 2;
      pixels.data.set([12 + 228 * bright, 19 + 204 * amount, 24 + 143 * amount - 96 * bright, 255], index * 4);
    });
    context.putImageData(pixels, 0, 0);
  }, [image]);
  return <canvas ref={canvas} width={image.width} height={image.height} role="img" aria-label={label} />;
}

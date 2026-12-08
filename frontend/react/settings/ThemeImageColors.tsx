import { rgbHex } from "../../image-theme-colors";
import { imageThemePalette } from "../../image-theme-palette";
import type { ThemeImage } from "../../theme-image";
import { useI18n } from "../i18n";

type Swatch = { hex: string; caption?: string };

function ColorPalette({ label, swatches }: { label: string; swatches: Swatch[] }) {
  return <div>
    <p className="settings-theme-color-label">{label}</p>
    <ul className="settings-theme-swatches" aria-label={label}>
      {swatches.map(({ hex, caption }, index) => <li key={index}>
        <span className="settings-theme-swatch" aria-hidden="true" style={{ backgroundColor: hex }} />
        <code>{hex.toUpperCase()}</code>
        {caption && <span className="small">{caption}</span>}
      </li>)}
    </ul>
  </div>;
}

export function ThemeImageColors({ image, balance }: { image: ThemeImage; balance: number }) {
  const { language, t } = useI18n();
  const percentage = new Intl.NumberFormat(language, { style: "percent", maximumFractionDigits: 1 });
  const detected = image.swatches
    ? image.swatches.map(({ color, share }) => ({ hex: rgbHex(color), caption: percentage.format(share) }))
    : [...new Set([image.colors.primary, image.colors.secondary, image.colors.base].map(rgbHex))].map(hex => ({ hex }));
  const palette = imageThemePalette(image.colors, balance);
  const applied = [
    { hex: palette.panel, caption: t("settings_theme_image_color_surface") },
    { hex: palette.fill, caption: t("settings_theme_image_color_control") },
    { hex: palette.accent, caption: t("settings_theme_image_color_accent") },
    { hex: palette.accent2, caption: t("settings_theme_image_color_secondary") },
  ];
  return <div className="settings-theme-palettes">
    <ColorPalette label={t("settings_theme_image_detected_colors")} swatches={detected} />
    <ColorPalette label={t("settings_theme_image_applied_colors")} swatches={applied} />
  </div>;
}

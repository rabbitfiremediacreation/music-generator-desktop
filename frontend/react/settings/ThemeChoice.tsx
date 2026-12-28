import { artwork } from "../../observer/assets";
import { setTheme, type DesktopTheme } from "../../desktop-theme";

interface Props {
  id: DesktopTheme;
  name: string;
  /** Release that this theme belongs to. */
  version?: string;
  checked: boolean;
  disabled: boolean;
}

/** A theme with a small preview in its own colors. Choosing it applies it at once. */
export function ThemeChoice({ id, name, version, checked, disabled }: Props) {
  return <label className="settings-theme-option">
    <input type="radio" name="desktop-theme" value={id} checked={checked} disabled={disabled} onChange={() => setTheme(id)} />
    <ThemePreview id={id} />
    <span className="settings-theme-name">{name}{version && <> <span className="settings-theme-version">{version}</span></>}</span>
  </label>;
}

/** Stands in for the image theme until there is an image. A button, so that arrow keys between the themes never open the file picker. */
export function AddImageTheme({ name, disabled, onPick }: { name: string; disabled: boolean; onPick: () => void }) {
  return <button type="button" className="settings-theme-option" disabled={disabled} onClick={onPick}>
    <ThemePreview id="custom-image" />
    <span className="settings-theme-name">{name}</span>
    <span className="settings-theme-add" aria-hidden="true">+</span>
  </button>;
}

function ThemePreview({ id }: { id: DesktopTheme }) {
  const image = id === "observer" && artwork("rain-still.webp");
  return <span className="settings-theme-preview" data-theme={id} aria-hidden="true"
    style={image ? { background: `url("${image}") center 35% / cover` } : undefined}>
    <span className="settings-theme-preview-controls" />
    <span className="settings-theme-preview-wave"><span /><span /><span /><span /><span /></span>
  </span>;
}

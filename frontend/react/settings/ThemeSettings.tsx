import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import {
  currentTheme, currentThemeImage, currentThemeImageBalance, desktopThemes,
  removeThemeImage, setTheme, setThemeImage, setThemeImageBalance, subscribeTheme,
} from "../../desktop-theme";
import { prepareThemeImage, themeImageAccept, themeImageMaxBytes } from "../../theme-image";
import { useI18n } from "../i18n";
import { ThemeImageColors } from "./ThemeImageColors";

export function ThemeSettings() {
  const { t } = useI18n();
  const theme = useSyncExternalStore(subscribeTheme, currentTheme);
  const image = useSyncExternalStore(subscribeTheme, currentThemeImage);
  const imageBalance = useSyncExternalStore(subscribeTheme, currentThemeImageBalance);
  const picker = useRef<HTMLInputElement>(null);
  const pending = useRef<AbortController>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  useEffect(() => () => pending.current?.abort(), []);

  async function chooseImage(file: File) {
    if (pending.current) return;
    if (file.size > themeImageMaxBytes) { setError("settings_theme_image_too_large"); return; }
    const request = new AbortController();
    pending.current = request;
    setLoading(true);
    setError("");
    const selected = await prepareThemeImage(file).catch(() => null);
    if (request.signal.aborted) return;
    if (selected) {
      try { setThemeImage(selected); }
      catch { setError("settings_theme_image_storage"); }
    } else setError("settings_theme_image_invalid");
    pending.current = null;
    setLoading(false);
  }

  function removeImage() {
    setError("");
    try { removeThemeImage(); }
    catch { setError("settings_theme_image_storage"); }
  }

  return <fieldset className="settings-theme" aria-describedby="settingsThemeHint">
    <legend>{t("settings_theme")}</legend>
    <div className="settings-theme-options">
      {desktopThemes.map(({ id, name }) => <label key={id} className="settings-theme-option">
        <input type="radio" name="desktop-theme" value={id} checked={theme === id}
          disabled={loading || (id === "custom-image" && image === null)} onChange={() => setTheme(id)} />
        <span className="settings-theme-preview" data-theme={id} aria-hidden="true">
          <span className="settings-theme-preview-controls" />
          <span className="settings-theme-preview-wave"><span /><span /><span /><span /><span /></span>
        </span>
        <span className="settings-theme-name">{id === "custom-image" ? t(name) : name}</span>
      </label>)}
    </div>
    <div className="settings-actions settings-theme-image-actions">
      <input ref={picker} hidden type="file" accept={themeImageAccept} aria-label={t("settings_theme_image_pick")}
        disabled={loading} onChange={event => {
          const file = event.currentTarget.files?.[0];
          event.currentTarget.value = "";
          if (file) void chooseImage(file);
        }} />
      <button type="button" className="sek" disabled={loading} onClick={() => picker.current?.click()}>{t("settings_theme_image_pick")}</button>
      {image !== null && <button type="button" className="sek" disabled={loading} onClick={removeImage}>{t("settings_theme_image_remove")}</button>}
    </div>
    <p className="small settings-theme-image-status" role="status">{loading ? t("settings_theme_image_loading") : image?.name}</p>
    {error && <p className="small err" role="alert">{t(error)}</p>}
    {image && <ThemeImageColors image={image} balance={imageBalance} />}
    {image !== null && <div className="settings-theme-image-balance">
      <label htmlFor="settingsThemeImageBalance">{t("settings_theme_image_balance")}</label>
      <input id="settingsThemeImageBalance" type="range" min={0} max={100} value={imageBalance} disabled={loading}
        aria-describedby="settingsThemeImageBalanceEnds" onChange={event => setThemeImageBalance(event.currentTarget.valueAsNumber)} />
      <div id="settingsThemeImageBalanceEnds" className="small settings-theme-image-balance-ends">
        <span>{t("settings_theme_image_balance_colors")}</span>
        <span>{t("settings_theme_image_balance_contrast")}</span>
      </div>
    </div>}
    <p id="settingsThemeHint" className="small">{t("settings_theme_hint")}</p>
  </fieldset>;
}

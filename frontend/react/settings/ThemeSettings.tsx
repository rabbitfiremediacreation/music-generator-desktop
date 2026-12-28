import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import {
  currentTheme, currentThemeImage, currentThemeImageBalance, releaseThemes,
  removeThemeImage, setThemeImage, setThemeImageBalance, standardThemes, subscribeTheme,
} from "../../desktop-theme";
import { prepareThemeImage, themeImageAccept, themeImageMaxBytes } from "../../theme-image";
import { ObserverSettings } from "../observer/ObserverSettings";
import { CyberSettings } from "../cybertek/CyberSettings";
import { useI18n } from "../i18n";
import { AddImageTheme, ThemeChoice } from "./ThemeChoice";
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
    <div className="settings-theme-group is-release" role="group" aria-labelledby="settingsReleaseThemes">
      <p id="settingsReleaseThemes" className="settings-theme-group-name">{t("settings_theme_release")}</p>
      <div className="settings-theme-options">
        {releaseThemes.map(release => <ThemeChoice key={release.id} {...release} checked={theme === release.id} disabled={loading} />)}
      </div>
    </div>
    <div className="settings-theme-group is-standard" role="group" aria-labelledby="settingsStandardThemes">
      <p id="settingsStandardThemes" className="settings-theme-group-name">{t("settings_theme_standard")}</p>
      <div className="settings-theme-options">
        {standardThemes.map(({ id, name }) => id === "custom-image" && image === null
          ? <AddImageTheme key={id} name={t(name)} disabled={loading} onPick={() => picker.current?.click()} />
          : <ThemeChoice key={id} id={id} name={id === "custom-image" ? t(name) : name} checked={theme === id} disabled={loading} />)}
      </div>
    </div>
    {theme === "observer" && <ObserverSettings/>}
    {theme === "cybertek" && <CyberSettings/>}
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

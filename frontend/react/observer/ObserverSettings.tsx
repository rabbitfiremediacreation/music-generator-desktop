import { useSyncExternalStore } from "react";
import { subscribeTheme } from "../../desktop-theme";
import { choices, currentObserver, updateObserver } from "../../observer/settings";
import { useMediaQuery } from "../cybertek/useMediaQuery";
import { useI18n } from "../i18n";

export function ObserverSettings() {
  const settings = useSyncExternalStore(subscribeTheme, currentObserver);
  const reduced = useMediaQuery("(prefers-reduced-motion: reduce)");
  const { t } = useI18n();
  return <div className="observer-settings">
    {(Object.keys(choices) as (keyof typeof choices)[]).map(key => <div key={key}>
      <p className="settings-theme-group-name" id={`observer-${key}`}>{t(`observer_${key}`)}</p>
      <div className="settings-layout-options" role="group" aria-labelledby={`observer-${key}`}>
        {choices[key].map(value => <button key={value} type="button" className="settings-layout-option"
          aria-pressed={settings[key] === value} onClick={() => updateObserver({ [key]: value })}>
          {t(`observer_${value}`)}
        </button>)}
      </div>
    </div>)}
    {reduced && <p className="small">{t("observer_reduced")}</p>}
  </div>;
}

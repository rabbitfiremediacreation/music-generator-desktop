import { useSyncExternalStore } from "react";
import {
  currentCyberSettings, cyberCharacters, cyberEffects, cyberMotions, cyberScenes, defaultCyberSettings, duoPalettes,
  hasFourColors, quadPalettes, shuffleCyberSettings, subscribeCyberSettings, toggleCyberEffect, updateCyberSettings,
} from "../../cybertek/settings";
import { Switch } from "../../Switch";
import { useI18n } from "../i18n";
import { RotationSelect } from "./RotationSelect";
import { useMediaQuery } from "./useMediaQuery";
import "./cyber-settings.css";

const palettes = [{ label: "cyber_palette_quad", choices: quadPalettes }, { label: "cyber_palette_duo", choices: duoPalettes }] as const;
const sliders = ["intensity", "glass"] as const;

/** Look and motion of the CyberTek theme. Every change applies and saves at once. */
export function CyberSettings() {
  const { t } = useI18n();
  const settings = useSyncExternalStore(subscribeCyberSettings, currentCyberSettings);
  const reducedMotion = useMediaQuery("(prefers-reduced-motion: reduce)");

  return <div className="cyber-settings">
    <fieldset>
      <legend>{t("cyber_palette")}</legend>
      {palettes.map(({ label, choices }) => <div key={label} role="group" aria-label={t(label)} className="cyber-palettes">
        <p className="small" aria-hidden="true">{t(label)}</p>
        <div className="cyber-choices">
          {choices.map(({ id, name }) => <label key={id} className="cyber-choice">
            <input type="radio" name="cyber-palette" value={id} checked={settings.palette === id}
              onChange={() => updateCyberSettings({ palette: id })} />
            <span className="cyber-swatch" data-theme="cybertek" data-cyber-palette={id} aria-hidden="true" />
            <span>{name}</span>
          </label>)}
        </div>
      </div>)}
    </fieldset>
    {hasFourColors(settings.palette) && <RotationSelect label={t("cyber_color_rotation")} value={settings.colorRotation}
      onChange={colorRotation => updateCyberSettings({ colorRotation })} />}
    <fieldset>
      <legend>{t("cyber_scene")}</legend>
      <div className="cyber-choices is-wide">
        {cyberScenes.map(id => <label key={id} className="cyber-choice">
          <input type="radio" name="cyber-scene" value={id} checked={settings.scene === id}
            onChange={() => updateCyberSettings({ scene: id })} />
          <span className={`cyber-thumb is-${id}`} aria-hidden="true" />
          <span>{t(`cyber_scene_${id}`)}</span>
        </label>)}
      </div>
    </fieldset>
    <RotationSelect label={t("cyber_scene_rotation")} value={settings.sceneRotation}
      onChange={sceneRotation => updateCyberSettings({ sceneRotation })} />
    <fieldset>
      <legend>{t("cyber_character")}</legend>
      <div className="cyber-choices">
        {cyberCharacters.map(id => <label key={id} className="cyber-choice">
          <input type="radio" name="cyber-character" value={id} checked={settings.character === id}
            onChange={() => updateCyberSettings({ character: id })} />
          <span className={`cyber-portrait is-${id}`} aria-hidden="true" />
          <span>{t(`cyber_character_${id}`)}</span>
        </label>)}
      </div>
    </fieldset>
    <RotationSelect label={t("cyber_rotation")} value={settings.rotation} disabled={settings.character === "none"}
      onChange={rotation => updateCyberSettings({ rotation })} />
    <fieldset>
      <legend>{t("cyber_effects")}</legend>
      <div className="cyber-effects">
        {cyberEffects.map(id => <Switch key={id} label={t(`cyber_effect_${id}`)} checked={settings.effects.includes(id)}
          onChange={event => toggleCyberEffect(id, event.currentTarget.checked)} />)}
      </div>
    </fieldset>
    <div className="cyber-sliders">
      {sliders.map(id => <label key={id}>
        <span>{t(`cyber_${id}`)} <output>{settings[id]} %</output></span>
        <input type="range" min={0} max={100} value={settings[id]}
          onChange={event => updateCyberSettings({ [id]: event.currentTarget.valueAsNumber })} />
      </label>)}
    </div>
    <label className="field">
      <span className="lbl">{t("cyber_motion")}</span>
      <select value={reducedMotion ? "off" : settings.motion} disabled={reducedMotion}
        onChange={event => updateCyberSettings({ motion: cyberMotions.find(id => id === event.currentTarget.value) })}>
        {cyberMotions.map(id => <option key={id} value={id}>{t(`cyber_motion_${id}`)}</option>)}
      </select>
    </label>
    <p className="small">{t(reducedMotion ? "cyber_motion_reduced" : "cyber_motion_hint")}</p>
    <div className="settings-actions">
      <button type="button" className="sek" onClick={() => shuffleCyberSettings()}>{t("cyber_shuffle")}</button>
      <button type="button" className="sek" onClick={() => updateCyberSettings(defaultCyberSettings)}>{t("cyber_reset")}</button>
    </div>
  </div>;
}

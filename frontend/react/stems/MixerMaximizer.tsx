import { defaultMaximizer, type MaximizerSettings } from "../../stems";
import { useI18n } from "../i18n";
import { MixerKnob, type Gesture } from "./MixerControls";

const modes = ["adaptive", "clip", "bands"] as const;

/** Raises the mix behind the master fader. A second click on the active algorithm switches the maximizer off. */
export function MixerMaximizer({ settings = defaultMaximizer, gesture, change }: {
  settings?: MaximizerSettings; gesture: Gesture; change: (settings: MaximizerSettings) => void;
}) {
  const { t } = useI18n();
  const title = t("master_maximizer");
  return <div className="mixer-maximizer" role="group" aria-label={`MASTER · ${title}`}>
    <MixerKnob caption="MAX" label={`MASTER · ${title}`} title={`${title}: ${t("stem_maximizer_hint")}`} value={settings.gain_db} min={0} max={12}
      neutral={defaultMaximizer.gain_db} step={.1} disabled={settings.mode === "off"} format={value => `+${Number(value.toFixed(1))} dB`}
      gesture={gesture} change={gain_db => change({ ...settings, gain_db })} />
    <div className="mixer-maximizer-modes">
      {modes.map(mode => <button type="button" key={mode} className="sek mixer-dynamics-switch" aria-pressed={settings.mode === mode}
        aria-label={`MASTER · ${title} · ${t(`master_${mode}`)}`} title={t(`stem_maximizer_${mode}_hint`)}
        onClick={() => change({ ...settings, mode: settings.mode === mode ? "off" : mode })}>{t(`master_${mode}`)}</button>)}
    </div>
  </div>;
}

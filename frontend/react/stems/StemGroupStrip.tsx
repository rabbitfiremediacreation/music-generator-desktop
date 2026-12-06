import { compressorTuning, neutralFx, type StemGroupSettings } from "../../stems";
import type { TrackGroup } from "../../stem-groups";
import { useI18n } from "../i18n";
import { MixerFader, MixerKnob, type Gesture } from "./MixerControls";
import { MixerDynamics } from "./MixerDynamics";
import { MixerMeter } from "./MixerMeter";
import { MixerTone } from "./MixerTone";
import type { TransportStore } from "./useStemTransport";

export function StemGroupStrip({ group, settings, rate, expanded, toggle, change, gesture, store }: {
  group: TrackGroup; settings: StemGroupSettings; rate: number; expanded: boolean;
  toggle: () => void; change: (value: Partial<StemGroupSettings>) => void; gesture: Gesture; store: TransportStore;
}) {
  const { t } = useI18n();
  const name = t(`stem_group_${group}`);
  const stripName = `${name} · ${t("stem_group_channel")}`;
  const fx = { ...neutralFx, ...settings.fx };
  return <section className={`mixer-channel mixer-group-strip stem-role-${group}`} aria-label={stripName}>
    <header className="mixer-strip-header">
      <button className="mixer-group-toggle" type="button" aria-expanded={expanded}
        aria-label={`${name} · ${t("stem_group_toggle")}`} title={t("stem_group_toggle")} onClick={toggle}>
        <span className="mixer-channel-name">{name}</span>
      </button>
    </header>
    <div className="mixer-channel-body">
      <div className="mixer-channel-knobs">
        <MixerTone name={stripName} fx={fx} rate={rate} gesture={gesture} change={fx => change({ fx })} extras />
        <MixerDynamics name={stripName} amount={fx.comp} legacyLimit={fx.limit} settings={fx.dynamics} gesture={gesture}
          changeSettings={dynamics => change({ fx: { ...fx, dynamics } })} />
      </div>
      <div className="mixer-level">
        <div className="mixer-toggles">
          <button type="button" className="mixer-mute" aria-pressed={Boolean(settings.mute)} aria-label={`${stripName} · MUTE`}
            onClick={() => change({ mute: !settings.mute })}>MUTE</button>
          <button type="button" className="mixer-solo" aria-pressed={Boolean(settings.solo)} aria-label={`${stripName} · SOLO`}
            onClick={() => change({ solo: !settings.solo })}>SOLO</button>
        </div>
        <div className="mixer-balance">
          <MixerKnob caption="BALANCE" label={`${stripName} · BALANCE`}
            value={(settings.pan ?? 0) * 100} min={-100} max={100} neutral={0} step={1} gesture={gesture}
            format={value => value === 0 ? "C" : `${value < 0 ? "L" : "R"} ${Math.round(Math.abs(value))}`}
            title={t("stem_pan")} change={pan => change({ pan: pan / 100 })} />
        </div>
        <MixerFader label={`${stripName} · ${t("stem_gain")}`} db={settings.gain_db ?? 0}
          off={Boolean(settings.gain_off)} change={(gain_db, gain_off) => change({ gain_db, gain_off })} gesture={gesture} />
        <MixerMeter name={stripName} group={group} store={store}
          threshold={compressorTuning(fx.comp, fx.dynamics).threshold_db} />
      </div>
    </div>
  </section>;
}

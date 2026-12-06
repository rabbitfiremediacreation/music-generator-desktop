import type { ComponentProps, ReactNode } from "react";
import { useI18n } from "../i18n";
import { InferenceSlider } from "./InferenceSlider";
import type { FormValues } from "./form-state";
import { KeyFields } from "./KeyFields";
import type { InferenceRange } from "../../types";
import { AceInferenceFields } from "./AceInferenceFields";

export function AdvancedFields({ values, update, risk, open, setOpen, steps, cfg, extras = true, ace, children }: {
  values: FormValues; update: (patch: Partial<FormValues>) => void; risk: boolean; open: boolean;
  setOpen: (open: boolean) => void; steps?: InferenceRange | true; cfg?: InferenceRange; extras?: boolean; children?: ReactNode;
  ace?: Omit<ComponentProps<typeof AceInferenceFields>, "children" | "temperature" | "mode">;
}) {
  const { t } = useI18n();
  const stepRange = steps === true ? { min: 1, max: 200, default: values.inference_steps } : steps;
  const synthesis = <>
        {stepRange && <InferenceSlider name="inference_steps" label={t("iterations")} title={extras ? t("iterations_tip") : undefined}
          value={values.inference_steps} defaultValue={stepRange.default} min={stepRange.min} max={stepRange.max}
          risk={risk} onChange={inference_steps => update({ inference_steps })} />}
        {cfg && <InferenceSlider name="cfg_scale" label={t("cfg_scale")} title={t("cfg_scale_tip")} size="S"
          value={values.cfg_scale} defaultValue={cfg.default} min={cfg.min} max={cfg.max} step={cfg.step ?? 0.5}
          onChange={cfg_scale => update({ cfg_scale })} />}
  </>;
  const temperature = extras && <InferenceSlider name="lm_temperature" label={t("variance")} title={t("variance_tip")} size="S"
    value={values.lm_temperature} defaultValue={0.85} min={0.3} max={1.5} step={0.05} format="temperature"
    onChange={lm_temperature => update({ lm_temperature })} />;
  return <details id="advBox" className="generation-advanced" open={open} onInvalid={() => setOpen(true)}>
    <summary onClick={event => { event.preventDefault(); setOpen(!open); }}>{t("advanced")}</summary>
    <div className="generation-advanced-body">
      {!ace && (stepRange || cfg || extras) && <div className="inference-grid">{synthesis}{temperature}</div>}
      {extras && <div className="inference-grid song-settings">
        <KeyFields keyscale={values.keyscale} onChange={keyscale => update({ keyscale })} />
        <label className="field"><span className="lbl">{t("timesig")}</span><select name="timesignature" value={values.timesignature} onChange={event => update({ timesignature: event.target.value })}><option value="">{t("vt_auto")}</option>{[["4",t("ts_default")],["3",t("ts_waltz")],["6","6/8"],["2",t("ts_march")]].map(([value,label]) => <option key={value} value={value}>{label}</option>)}</select></label>
        <label className="field"><span className="lbl" title={t("seed_tip")}>Seed</span><input name="seed" type="number" placeholder={t("seed_ph")} value={values.seed} onChange={event => update({ seed: event.target.value })} /></label>
      </div>}
      {ace && <AceInferenceFields {...ace} temperature={temperature}>{synthesis}</AceInferenceFields>}
      {children}
    </div>
  </details>;
}

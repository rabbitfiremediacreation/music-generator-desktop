import { Switch } from "../../Switch";
import { isMega53Aggregate, stemRole, type StemBackend, type StemCatalog } from "../../stems";
import type { StemEngine } from "../../types";
import { goals, maxSingleWindow, outputSelection, type InferenceOptions, type OutputSelection, type SeparationGoal } from "./separation-options";

type Translate = (key: string) => string;

export function stemEngineName(engine: StemEngine, accelerator: StemBackend) {
  if (engine === "pytorch") return "PyTorch";
  return accelerator === "mps" ? "audio.cpp (Metal)" : "audio.cpp (CPU)";
}

export function StemEngineField({ label, engine, accelerator, change }: {
  label: string; engine: StemEngine; accelerator: StemBackend; change: (value: StemEngine) => void;
}) {
  return <label className="field"><span className="lbl">{label}</span>
    <select value={engine} onChange={event => change(event.target.value as StemEngine)}>
      <option value="pytorch">PyTorch</option>
      <option value="audio_cpp">{stemEngineName("audio_cpp", accelerator)}</option>
    </select>
  </label>;
}

export function StemOutputFields({ native, selection, change, t }: {
  native: string[]; selection: OutputSelection; change: (value: OutputSelection) => void; t: Translate;
}) {
  const { roles, outputs, target, required } = outputSelection(native, selection);
  const mega53 = native.includes("vocal");
  const select = (selected: string[]) => change({ ...selection, selected });
  return <>
    <label className="field"><span className="lbl">{t("stem_goal")}</span><select value={selection.goal}
      onChange={event => change({ goal: event.target.value as SeparationGoal })}>
      {goals.map(goal => <option key={goal} value={goal}>{t(goal === "stem_pair" ? goal : `stem_${goal}`)}</option>)}
    </select></label>
    {selection.goal === "stem_pair" && <label className="field"><span className="lbl">{t("stem_track")}</span><select value={target}
      onChange={event => change({ goal: selection.goal, target: event.target.value })}>
      {native.map(role => <option key={role} value={role}>{stemRole(role, t)}</option>)}
    </select></label>}
    <fieldset className="stem-output">
      <legend className="lbl">{t("stem_roles")}</legend>
      {mega53 && selection.goal === "multitrack" && <div className="stem-row stem-output-presets">
        <button type="button" className="sek mini" onClick={() => select(roles)}>{t("stem_select_all")}</button>
        <button type="button" className="sek mini" onClick={() => select([])}>{t("stem_select_none")}</button>
        <button type="button" className="sek mini" onClick={() => select(roles.filter(role => !isMega53Aggregate(role)))}>{t("stem_select_without_aggregates")}</button>
        <button type="button" className="sek mini" onClick={() => select(roles.filter(isMega53Aggregate))}>{t("stem_select_only_aggregates")}</button>
      </div>}
      <div className="stem-output-grid">{roles.map(role => {
        const locked = role === required;
        const marker = locked ? "stem_role_required" : mega53 && isMega53Aggregate(role) ? "stem_role_aggregate" : undefined;
        return <Switch className="stem-check" key={role}
          label={<>{stemRole(role, t)}{marker && <small className="small"> · {t(marker)}</small>}</>}
          disabled={locked} checked={outputs.includes(role)} onChange={event => select(
            event.currentTarget.checked ? [...outputs, role] : outputs.filter(value => value !== role))} />;
      })}</div>
      {roles.includes("residual") && <p className="small">{t(mega53 ? "stem_mega53_mix_hint" : "stem_residual_hint")}</p>}
      {outputs.includes("instrumental") && <p className="small">{t(mega53 ? "stem_mega53_instrumental" : "stem_derived")}</p>}
    </fieldset>
  </>;
}

const backendNames: Record<StemBackend, string> = { cpu: "stem_cpu", mps: "stem_gpu_metal", cuda: "stem_gpu_cuda" };

export function StemBackendField({ catalog, backend, change, t }: {
  catalog?: StemCatalog; backend?: StemBackend; change: (backend?: StemBackend) => void; t: Translate;
}) {
  const devices = catalog?.accelerator === "cpu" || !catalog?.accelerator ? ["cpu"] as const : ["cpu", catalog.accelerator] as const;
  return <label className="field"><span className="lbl">{t("stem_backend")}</span>
    <select value={backend || ""} onChange={event => change(event.target.value as StemBackend || undefined)}>
      <option value="">{t("stem_backend_auto")}</option>
      {devices.map(device => <option key={device} value={device}>{t(backendNames[device])}</option>)}
    </select>
  </label>;
}

export function StemInferenceFields({ options, change, t }: {
  options: InferenceOptions; change: (value: InferenceOptions) => void; t: Translate;
}) {
  const split = !options.no_split;
  const numberField = (key: "overlap" | "segment" | "shifts" | "num_workers" | "transition_power", min: number, max: number, step: number | "any") =>
    <label className="field"><span className="lbl">{t(`stem_${key}`)}</span>
      <input type="number" value={options[key] ?? ""} min={min} max={max} step={step}
        placeholder={key === "segment" ? String(options.quality === "fast" ? 4 : 7.8) : undefined}
        onChange={event => change({ ...options, [key]: event.target.value === "" && key === "segment" ? undefined : Number(event.target.value) })}/>
    </label>;
  return <details className="stem-block"><summary>{t("stem_advanced")}</summary>
    <div className="stem-detail-body">
      <Switch className="stem-check" label={`${t("stem_no_split")} (≤ ${maxSingleWindow(options)} s)`}
        checked={!split} onChange={event => change({ ...options, no_split: event.currentTarget.checked, segment: undefined })} />
      <div className="stem-field-grid">
        {split && <>
          <label className="field"><span className="lbl">{t("stem_quality")}</span><select value={options.quality}
            onChange={event => change({ ...options, quality: event.target.value as InferenceOptions["quality"], segment: undefined })}>
            <option value="standard">{t("stem_standard")}</option><option value="fast">{t("stem_fast")}</option>
          </select></label>
          {numberField("segment", 1, 7.8, "any")}
          {numberField("overlap", 0, .99, "any")}
          {numberField("transition_power", 1, 4, "any")}
          {numberField("num_workers", 0, 4, 1)}
        </>}
        {numberField("shifts", 0, 10, 1)}
      </div>
      <p className="small">{t("stem_inference_hint")}</p>
    </div>
  </details>;
}

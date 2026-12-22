import { useRef } from "react";
import { InferenceGroup } from "../react/generation/InferenceGroup";
import { InferenceSlider } from "../react/generation/InferenceSlider";
import { useI18n } from "../react/i18n";
import type { TextBudget } from "../react/generation/text-budget";
import { Switch } from "../Switch";
import { FlashSamplingFields } from "./FlashCreativity";
import { FlashMethod } from "./FlashMethod";
import { FlashOctaves } from "./FlashOctaves";
import { FlashPlanCaption } from "./FlashPlanCaption";
import { FlashPlanFields } from "./FlashPlanFields";
import { flashText } from "./messages";
import { tuningText } from "./tuning-messages";
import type { FlashOptions } from "./types";

const composeModes = { auto: undefined, on: true, off: false } as const;
type ComposeMode = keyof typeof composeModes;

const withoutScore: FlashOptions = { score: undefined, score_semitones: undefined, score_octaves: undefined, source_song_id: undefined };

/** Tempo, key, meter and language are written into the model's plan, so they are labelled as hints. */
export function FlashFields({ options, onChange, instrumental, planBudget }: {
  options: FlashOptions; onChange: (options: FlashOptions) => void; instrumental: boolean; planBudget?: TextBudget | null;
}) {
  const { language } = useI18n();
  const text = flashText(language);
  const file = useRef<HTMLInputElement>(null);
  const update = (patch: FlashOptions) => onChange({ ...options, ...patch });
  const hasScore = Boolean(options.score?.trim());
  const compose = (Object.keys(composeModes) as ComposeMode[]).find(mode => composeModes[mode] === options.compose) ?? "auto";
  return <div className="inference-settings-groups" role="group" aria-label={text.options}>
    <InferenceGroup title={text.score_group} open={options.score !== undefined} help={<>
      <p id="flash-score-hint">{text.score_hint}</p>
      {hasScore && <p>{text.transpose_hint} {tuningText(language).octaves_hint}</p>}
    </>}>
      {!hasScore && <label className="field"><span className="lbl">{text.compose}</span>
        <select name="flash_compose" value={compose} onChange={event => update({ compose: composeModes[event.currentTarget.value as ComposeMode] })}>
          <option value="auto">{text.compose_auto}</option><option value="on">{text.compose_on}</option><option value="off">{text.compose_off}</option>
        </select>
      </label>}
      <label className="field"><span className="lbl">{text.score}</span>
        <textarea name="flash_score" rows={hasScore ? 10 : 3} spellCheck={false} className="flash-score-input" aria-describedby="flash-score-hint flash-score-rights"
          placeholder={"X:1\nM:4/4\nL:1/8\nK:C\nCDEF GABc|"} value={options.score ?? ""}
          onChange={event => update(event.currentTarget.value.trim() ? { score: event.currentTarget.value } : { ...withoutScore, score: "" })} />
      </label>
      <p className="small" id="flash-score-rights">{text.score_rights}</p>
      <div className="settings-actions">
        <input ref={file} type="file" hidden accept=".abc,text/plain,text/vnd.abc" aria-label={text.score_import} onChange={event => {
          const input = event.currentTarget, selected = input.files?.[0];
          void selected?.text().then(score => { update({ score, source_song_id: undefined }); input.value = ""; });
        }} />
        <button type="button" className="sek" onClick={() => file.current?.click()}>{text.score_import}</button>
        {hasScore && <button type="button" className="sek" onClick={() => update(withoutScore)}>{text.score_remove}</button>}
      </div>
      {hasScore && <div className="inference-grid">
        <InferenceSlider name="flash_semitones" size="S" label={text.transpose} title={text.transpose_hint} min={-12} max={12} defaultValue={0}
          value={options.score_semitones} onChange={semitones => update({ score_semitones: semitones || undefined })} />
        <FlashOctaves options={options} update={update} />
      </div>}
    </InferenceGroup>
    <InferenceGroup title={text.hints_group} help={text.hints_text}>
      <FlashPlanFields options={options} update={update} instrumental={instrumental} />
    </InferenceGroup>
    <FlashPlanCaption options={options} update={update} budget={planBudget} />
    <FlashSamplingFields options={options} update={update} />
    <FlashMethod options={options} update={update} />
  </div>;
}

export function FlashDurationSwitch({ options, onChange }: { options: FlashOptions; onChange: (options: FlashOptions) => void }) {
  const text = flashText(useI18n().language);
  return <>
    <Switch className="duration-override" name="flash_auto_duration" label={text.auto_duration} checked={options.auto_duration === true}
      aria-describedby={options.auto_duration ? "flash-auto-duration-hint" : undefined}
      onChange={event => onChange({ ...options, auto_duration: event.currentTarget.checked })} />
    {options.auto_duration && <span className="small" id="flash-auto-duration-hint">{text.auto_duration_hint}</span>}
  </>;
}

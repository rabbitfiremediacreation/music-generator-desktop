import { InferenceGroup } from "../react/generation/InferenceGroup";
import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import { tuningText } from "./tuning-messages";
import type { FlashOptions, FlashSampler, FlashSettingProps } from "./types";

const samplers: FlashSampler[] = ["midpoint", "euler", "ab3"];
const DEFAULT_REDO = 16, FRAMES_PER_SECOND = 25;
const overlaps = [12, DEFAULT_REDO, 32] as const;

/** How the written music becomes sound. The form converts the steps when the method changes. */
export function FlashMethod({ options, update }: FlashSettingProps) {
  const { language } = useI18n(), text = tuningText(language), whole = options.streaming === false;
  const seconds = (frames: number) => (frames / FRAMES_PER_SECOND).toLocaleString(language, { maximumFractionDigits: 2 });
  return <InferenceGroup title={text.rendering_group}>
    <label className="field"><span className="lbl">{text.sampler}</span>
      <select name="flash_sampler" aria-describedby="flash-sampler-hint" value={options.sampler ?? "midpoint"}
        onChange={event => update({ sampler: samplers.find(name => name !== "midpoint" && name === event.currentTarget.value) })}>
        {samplers.map(name => <option key={name} value={name}>{text.samplers[name]}</option>)}
      </select>
    </label>
    <p className="small" id="flash-sampler-hint">{text.sampler_hint}</p>
    <Switch name="flash_whole" label={text.whole} checked={whole} aria-describedby="flash-whole-hint"
      onChange={event => update({ streaming: event.currentTarget.checked ? false : undefined })} />
    <p className="small" id="flash-whole-hint">{text.whole_hint}</p>
    {!whole && <>
      <label className="field"><span className="lbl">{text.redo}</span>
        <select name="flash_redo" aria-describedby="flash-redo-hint" value={options.redo ?? DEFAULT_REDO}
          onChange={event => update({ redo: overlaps.find(frames => frames !== DEFAULT_REDO && frames === Number(event.currentTarget.value)) satisfies FlashOptions["redo"] })}>
          {overlaps.map(frames => <option key={frames} value={frames}>{(frames === DEFAULT_REDO ? text.redo_default : text.redo_frames)(seconds(frames))}</option>)}
        </select>
      </label>
      <p className="small" id="flash-redo-hint">{text.redo_hint}</p>
    </>}
  </InferenceGroup>;
}

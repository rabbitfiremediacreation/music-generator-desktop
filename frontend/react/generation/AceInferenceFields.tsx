import type { ReactNode } from "react";
import { Switch } from "../../Switch";
import type { AceOptions } from "../../ace-parameters";
import type { ModelSelection, RemixMode } from "../../types";
import { useI18n } from "../i18n";
import { aceHelp } from "./ace-help";
import { InferenceGroup } from "./InferenceGroup";
import { InferenceSlider } from "./InferenceSlider";
import { LoraFields } from "./LoraFields";
import { NegativePromptField } from "./NegativePromptField";
import { aceShiftDefault, defaultAceTrack, isContinuousAce, negativePromptActive, type ModelInferenceDraft } from "./model-inference";

const tracks = ["vocals", "backing_vocals", "drums", "bass", "guitar", "keyboard", "percussion", "strings",
  "synth", "fx", "brass", "woodwinds"];

export function AceInferenceFields({ selection, draft, update, mode, children, temperature, reuseCodes }: {
  selection?: ModelSelection | null;
  draft: ModelInferenceDraft;
  update: (patch: ModelInferenceDraft) => void;
  mode?: RemixMode;
  children: ReactNode;
  temperature?: ReactNode;
  reuseCodes?: string;
}) {
  const { language } = useI18n();
  const de = language === "de";
  const ace = draft.ace ?? {};
  const set = (patch: AceOptions) => update({ ace: { ...ace, ...patch } });
  const cover = mode === "cover" || mode === "cover-nofsq";
  const lmSeed = ace.lm_seed === undefined ? "linked" : ace.lm_seed === -1 ? "random" : "fixed";
  const direct = ace.skip_lm || Boolean(ace.audio_codes?.trim());
  const help = aceHelp(de, aceShiftDefault(selection));
  return <div className="inference-settings-groups">
    <InferenceGroup title={de ? "Synthese" : "Synthesis"} open>
      <div className="inference-grid">
        {children}
        {!isContinuousAce(selection) && !ace.custom_timesteps && <InferenceSlider name="shift" label="Shift" help={help.shift} min={0} max={10}
          value={ace.shift} defaultValue={aceShiftDefault(selection)} step={0.1} onChange={shift => set({ shift })} />}
        <label className="field"><span className="lbl">Solver</span>
          <select name="solver" value={ace.solver ?? "euler"} onChange={event => set({ solver: event.currentTarget.value })}>
            {["euler", "sde", "dpm3m", "stork4"].map(solver => <option key={solver}>{solver}</option>)}
          </select>
        </label>
        {ace.solver === "stork4" && <InferenceSlider name="stork_substeps" label={de ? "Stork-Teilschritte" : "Stork substeps"} help={help.stork_substeps}
          value={ace.stork_substeps} defaultValue={10} size="S" min={1} max={64} onChange={stork_substeps => set({ stork_substeps })} />}
        <InferenceSlider name="dcw_scaler" label="DCW" help={help.dcw_scaler} value={ace.dcw_scaler} defaultValue={0} step={0.05} size="S" min={0} max={2}
          onChange={dcw_scaler => set({ dcw_scaler })} />
        <label className="field"><span className="lbl">{de ? "DCW-Modus" : "DCW mode"}</span>
          <select name="dcw_mode" value={ace.dcw_mode ?? "low"} onChange={event => set({ dcw_mode: event.currentTarget.value })}>
            {["low", "high", "double", "pix"].map(item => <option key={item}>{item}</option>)}
          </select>
        </label>
        {ace.dcw_mode === "double" && <InferenceSlider name="dcw_high_scaler" label="DCW High" help={help.dcw_high_scaler}
          value={ace.dcw_high_scaler} defaultValue={0} step={0.05} size="S" min={0} max={2} onChange={dcw_high_scaler => set({ dcw_high_scaler })} />}
        <InferenceSlider name="latent_shift" label="Latent Shift" help={help.latent_shift} value={ace.latent_shift} defaultValue={0} step={0.05} size="S"
          min={-5} max={5} exactMin={-3.4028234663852886e38} exactMax={3.4028234663852886e38} onChange={latent_shift => set({ latent_shift })} />
        <InferenceSlider name="latent_rescale" label="Latent Rescale" help={help.latent_rescale} value={ace.latent_rescale} defaultValue={1} step={0.05} size="S"
          min={0} max={5} exactMin={-3.4028234663852886e38} exactMax={3.4028234663852886e38} onChange={latent_rescale => set({ latent_rescale })} />
      </div>
      <label className="field"><span className="lbl">{de ? "Eigene Zeitschritte (CSV)" : "Custom timesteps (CSV)"}</span>
        <input name="custom_timesteps" value={ace.custom_timesteps ?? ""} placeholder="1,0.75,0.5,0.25,0"
          onChange={event => set({ custom_timesteps: event.currentTarget.value || undefined })} />
      </label>
      {selection?.provider === "ace-step" && <LoraFields selection={selection} value={draft.lora} onChange={lora => update({ lora })} />}
    </InferenceGroup>
    {!mode && <InferenceGroup title={de ? "Sprachmodell und Audio-Codes" : "Language model and audio codes"}>
      {!ace.audio_codes?.trim() && <Switch name="skip_lm" label={de ? "Sprachmodell überspringen" : "Skip language model"}
        checked={ace.skip_lm === true} onChange={event => set({ skip_lm: event.currentTarget.checked || undefined })} />}
      {!direct && <>
        <div className="inference-grid">
          {temperature}
          <InferenceSlider name="lm_cfg_scale" label="LM CFG" min={0} max={20} value={ace.lm_cfg_scale} defaultValue={2} step={0.1} size="S"
            onChange={lm_cfg_scale => set({ lm_cfg_scale })} />
          <InferenceSlider name="lm_top_p" label="LM Top-p" min={0} max={1} value={ace.lm_top_p} defaultValue={0.9} step={0.01} size="S"
            onChange={lm_top_p => set({ lm_top_p })} />
          <InferenceSlider name="lm_top_k" label="LM Top-k" min={0} max={1000} value={ace.lm_top_k} defaultValue={0} size="S"
            onChange={lm_top_k => set({ lm_top_k })} />
          <label className="field"><span className="lbl">{de ? "LM-Seed-Modus" : "LM seed mode"}</span>
            <select name="lm_seed_mode" value={lmSeed} onChange={event => set({
              lm_seed: event.currentTarget.value === "linked" ? undefined : event.currentTarget.value === "random" ? -1 : 0,
            })}>
              <option value="linked">{de ? "Song-Seed verwenden" : "Use song seed"}</option>
              <option value="random">{de ? "Eigenen Zufallswert erzeugen" : "Use an independent random seed"}</option>
              <option value="fixed">{de ? "Fest vorgeben" : "Use a fixed seed"}</option>
            </select>
          </label>
          {lmSeed === "fixed" && <InferenceSlider name="lm_seed" label={de ? "LM-Seed" : "LM seed"} min={0} max={9999}
            exactMax={4_294_967_295} value={ace.lm_seed} defaultValue={0} onChange={lm_seed => set({ lm_seed })} />}
        </div>
        {negativePromptActive(selection, draft, mode) && <NegativePromptField planning value={ace.lm_negative_prompt}
          onChange={lm_negative_prompt => set({ lm_negative_prompt })} />}
        <Switch name="use_cot_caption" label={de ? "Beschreibung vom Sprachmodell überarbeiten lassen" : "Let the language model rewrite the description"}
          checked={draft.keep_caption === false} onChange={event => update({ keep_caption: !event.currentTarget.checked })} />
      </>}
      <label className="field"><span className="lbl">{de ? "Audio-Codes (CSV)" : "Audio codes (CSV)"}</span>
        <textarea name="audio_codes" rows={3} maxLength={24000} value={ace.audio_codes ?? ""} placeholder="3101,11837,27514"
          onChange={event => set({ audio_codes: event.currentTarget.value || undefined })} />
      </label>
      {reuseCodes && <button className="sek" type="button" onClick={() => set({ audio_codes: reuseCodes })}>
        {de ? "Audio-Codes der Vorlage übernehmen" : "Reuse audio codes from the source song"}
      </button>}
    </InferenceGroup>}
    {mode && mode !== "extend" && <InferenceGroup title={de ? "Audio-Referenz" : "Reference audio"}>
      <div className="inference-grid">
        {cover && <>
          <InferenceSlider name="audio_cover_strength" label={de ? "Stärke der Audio-Referenz" : "Audio reference strength"}
            value={ace.audio_cover_strength} defaultValue={mode === "cover" ? 0.2 : 0.4} step={0.01} min={0} max={1}
            onChange={audio_cover_strength => set({ audio_cover_strength })} />
          <InferenceSlider name="cover_noise_strength" label={de ? "Nähe zur Vorlage beim Start" : "Source blend in initial noise"}
            value={ace.cover_noise_strength} defaultValue={0} step={0.01} min={0} max={1}
            onChange={cover_noise_strength => set({ cover_noise_strength })} />
        </>}
        {mode === "repaint" && <>
          <InferenceSlider name="repainting_start" label={de ? "Bereichsanfang (s)" : "Range start (s)"} min={-600} max={600} step={0.1}
            value={ace.repainting_start} defaultValue={0} onChange={repainting_start => set({ repainting_start })} />
          <InferenceSlider name="repainting_end" label={de ? "Bereichsende (s)" : "Range end (s)"} min={-1} max={600} step={0.1}
            value={ace.repainting_end} defaultValue={-1} onChange={repainting_end => set({ repainting_end })} />
          <p className="small">{de ? "Ein negativer Anfang verlängert die Vorlage nach vorne. −1 setzt das Ende automatisch." :
            "A negative start extends the audio before the source. −1 sets the end automatically."}</p>
        </>}
        {(mode === "extract" || mode === "complete") && <label className="field">
          <span className="lbl">{de ? "Zielspur" : "Target track"}</span>
          <select name="track" value={ace.track ?? defaultAceTrack(mode)} onChange={event => set({ track: event.currentTarget.value })}>
            {tracks.map(track => <option key={track}>{track}</option>)}
          </select>
        </label>}
      </div>
    </InferenceGroup>}
    {mode !== "extend" && <InferenceGroup title={de ? "Ausgabe" : "Output"}>
      <div className="inference-grid">
        <label className="field"><span className="lbl">{de ? "Audioformat" : "Audio format"}</span>
          <select name="output_format" value={ace.output_format ?? "wav16"} onChange={event => set({
            output_format: event.currentTarget.value as AceOptions["output_format"],
          })}>
            <option value="wav16">WAV · PCM 16 Bit</option>
            <option value="wav24">WAV · PCM 24 Bit</option>
            <option value="wav32">WAV · Float 32 Bit</option>
            <option value="mp3">MP3</option>
          </select>
        </label>
        {(ace.output_format === undefined || ace.output_format === "wav16" || ace.output_format === "wav24") && <InferenceSlider name="peak_clip" label={de ? "Spitzen-Clipping (ppm)" : "Peak clipping (ppm)"}
          value={ace.peak_clip} defaultValue={0} min={0} max={999} onChange={peak_clip => set({ peak_clip })} />}
        {ace.output_format === "mp3" && <label className="field"><span className="lbl">{de ? "MP3-Bitrate (kbit/s)" : "MP3 bitrate (kbps)"}</span>
          <select name="mp3_bitrate" value={ace.mp3_bitrate ?? 128} onChange={event => set({ mp3_bitrate: Number(event.currentTarget.value) })}>
            {[32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320].map(bitrate => <option key={bitrate}>{bitrate}</option>)}
          </select>
        </label>}
      </div>
    </InferenceGroup>}
  </div>;
}

import { InferenceSlider } from "./react/generation/InferenceSlider";
import { TEXT2MIDI_DEFAULT_MAX_TOKENS, TEXT2MIDI_DEFAULT_TEMPERATURE, TEXT2MIDI_MAX_TEMPERATURE, TEXT2MIDI_MAX_TOKENS, type Text2midiOptions } from "./text2midi";

/** MIDI token budget and sampling. Mount from GenerationForm when #287 wires text2midi_options. */
export function Text2midiFields({ options, onChange, embedded = false }: {
  options: Text2midiOptions;
  embedded?: boolean;
  onChange: (options: Text2midiOptions) => void;
}) {
  return <div className="inference-grid">
    <InferenceSlider name="max_tokens" label="Max tokens" min={1} max={TEXT2MIDI_MAX_TOKENS}
      size="L" defaultValue={TEXT2MIDI_DEFAULT_MAX_TOKENS} value={options.max_tokens}
      onChange={max_tokens => onChange({ ...options, max_tokens })} />
    <InferenceSlider name="temperature" label="Temperature" min={0} max={TEXT2MIDI_MAX_TEMPERATURE} step={0.05}
      size="S" defaultValue={TEXT2MIDI_DEFAULT_TEMPERATURE} value={options.temperature}
      onChange={temperature => onChange({ ...options, temperature })} />
    {!embedded && <button className="sek secondary" type="button" onClick={() => onChange({})}>Model default</button>}
  </div>;
}

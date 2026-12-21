interface Props {
  label: string; value: number; range: readonly [number, number]; step: number; text: string;
  /** Frequencies move in equal steps per octave. */
  logarithmic?: boolean; onChange: (value: number) => void;
}

const STEPS_PER_OCTAVE = 12;

/** One labelled range input with its value as text. */
export function MasterSlider({ label, value, range: [lowest, highest], step, text, logarithmic, onChange }: Props) {
  const position = logarithmic ? Math.log2(value) : value;
  const bounds = logarithmic ? [Math.log2(lowest), Math.log2(highest)] : [lowest, highest];
  const valueAt = (position: number) => logarithmic ? roundFrequency(2 ** position, lowest, highest) : position;
  return <label>
    <span>{label}</span>
    <input type="range" min={bounds[0]} max={bounds[1]} step={logarithmic ? 1 / STEPS_PER_OCTAVE : step} value={position} aria-valuetext={text}
      onChange={event => onChange(valueAt(event.currentTarget.valueAsNumber))} />
    <output>{text}</output>
  </label>;
}

/** Two significant digits are precise enough for an equalizer and easy to read. */
function roundFrequency(frequency: number, lowest: number, highest: number) {
  return Math.min(highest, Math.max(lowest, Number(frequency.toPrecision(2))));
}

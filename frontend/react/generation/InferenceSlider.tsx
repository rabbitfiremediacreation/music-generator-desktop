import { useId, type ComponentProps } from "react";
import { MasterInfo } from "../../mastering/MasterInfo";
import { Slider } from "./Slider";
import "./inference-sliders.css";

export type SliderSize = "S" | "M" | "L" | "XL";

type Props = Omit<ComponentProps<typeof Slider>, "value" | "onChange"> & {
  value?: number;
  defaultValue: number;
  size?: SliderSize;
  /** Explanation behind an info button next to the label and in the tooltip of the slider. */
  help?: string;
  onChange: (value: number) => void;
};

/** Use the studio slider with a model default and a responsive width. */
export function InferenceSlider({
  label, title, help, value, defaultValue, size = "M", ...slider
}: Props) {
  const current = value !== undefined && Number.isFinite(value) ? value : defaultValue;
  const helpId = useId();
  return <div className="field inference-slider-field" data-size={size}>
    <div className="inference-slider-label">
      <span className="lbl" title={title}>{label}</span>
      {help && <MasterInfo id={helpId} label={label} text={help} />}
    </div>
    <Slider {...slider} label={label} title={title ?? help} value={current} />
  </div>;
}

import type { ComponentProps } from "react";
import { Slider } from "./Slider";
import "./inference-sliders.css";

export type SliderSize = "S" | "M" | "L" | "XL";

type Props = Omit<ComponentProps<typeof Slider>, "value" | "onChange"> & {
  value?: number;
  defaultValue: number;
  size?: SliderSize;
  onChange: (value: number) => void;
};

/** Use the studio slider with a model default and a responsive width. */
export function InferenceSlider({
  label, title, value, defaultValue, size = "M", ...slider
}: Props) {
  const current = value !== undefined && Number.isFinite(value) ? value : defaultValue;
  return <div className="field inference-slider-field" data-size={size}>
    <span className="lbl" title={title}>{label}</span>
    <Slider {...slider} label={label} title={title} value={current} />
  </div>;
}

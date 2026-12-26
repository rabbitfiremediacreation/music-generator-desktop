import { useState, type PointerEvent } from "react";
import type { LossPoint } from "./types";

const WIDTH = 320, HEIGHT = 64, MARGIN = 4;

/** Scale the points to the drawing area. The lower edge stands for `lowest`. */
function positions(points: LossPoint[], lowest: number) {
  const last = points[points.length - 1][0], first = points[0][0];
  const range = Math.max(...points.map(([, value]) => value)) - lowest || 1;
  return points.map(([step, value]) => ({
    x: MARGIN + (step - first) / Math.max(1, last - first) * (WIDTH - 2 * MARGIN),
    y: HEIGHT - MARGIN - (value - lowest) / range * (HEIGHT - 2 * MARGIN),
  }));
}

interface Props {
  points: LossPoint[];
  lowest: number;
  /** The step that gets a dot. */
  marked?: number;
  label: string;
  hint: string;
  describe: (point: LossPoint) => string;
}

/** A small curve over the steps of a training. It names the value under the pointer, or else the latest one. */
export function StepChart({ points, lowest, marked, label, hint, describe }: Props) {
  const [chosen, setChosen] = useState<number | null>(null);
  const line = positions(points, lowest), index = chosen !== null && points[chosen] ? chosen : points.length - 1;
  const dot = line[points.findIndex(([step]) => step === marked)];
  const follow = ({ currentTarget, clientX }: PointerEvent<SVGSVGElement>) => {
    const { left, width } = currentTarget.getBoundingClientRect(), x = (clientX - left) / width * WIDTH;
    setChosen(line.reduce((best, point, position) => Math.abs(point.x - x) < Math.abs(line[best].x - x) ? position : best, 0));
  };
  return <figure className="training-loss">
    <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} preserveAspectRatio="none" role="img" aria-label={label}
      onPointerMove={follow} onPointerLeave={() => setChosen(null)}>
      <line className="training-loss-axis" x1={0} x2={WIDTH} y1={HEIGHT - MARGIN} y2={HEIGHT - MARGIN} />
      <polyline points={line.map(({ x, y }) => `${x},${y}`).join(" ")} />
      {dot && <line className="training-loss-best" x1={dot.x} x2={dot.x} y1={dot.y} y2={dot.y} />}
      {chosen !== null && <line className="training-loss-cursor" x1={line[index].x} x2={line[index].x} y1={0} y2={HEIGHT} />}
    </svg>
    <p className="training-loss-value small">{describe(points[index])}</p>
    <figcaption className="small">{hint}</figcaption>
  </figure>;
}

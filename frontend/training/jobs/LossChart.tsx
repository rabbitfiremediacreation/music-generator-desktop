import { useState, type PointerEvent } from "react";
import { useI18n } from "../../react/i18n";
import type { LossPoint } from "./types";

const WIDTH = 320, HEIGHT = 64, MARGIN = 4;

/** Scale the points to the drawing area. The loss axis begins at 0, so small changes look small. */
function positions(points: LossPoint[]) {
  const last = points[points.length - 1][0], first = points[0][0];
  const highest = Math.max(...points.map(([, loss]) => loss)) || 1;
  return points.map(([step, loss]) => ({
    x: MARGIN + (step - first) / Math.max(1, last - first) * (WIDTH - 2 * MARGIN),
    y: HEIGHT - MARGIN - loss / highest * (HEIGHT - 2 * MARGIN),
  }));
}

/** A small curve of the loss. It names the value under the pointer, or else the latest one. */
export function LossChart({ points }: { points: LossPoint[] }) {
  const { t, language } = useI18n(), [chosen, setChosen] = useState<number | null>(null);
  const number = new Intl.NumberFormat(language, { maximumFractionDigits: 3 });
  const line = positions(points), index = chosen !== null && points[chosen] ? chosen : points.length - 1;
  const [step, loss] = points[index], [firstStep, firstLoss] = points[0], [lastStep, lastLoss] = points[points.length - 1];
  const follow = ({ currentTarget, clientX }: PointerEvent<SVGSVGElement>) => {
    const { left, width } = currentTarget.getBoundingClientRect(), x = (clientX - left) / width * WIDTH;
    setChosen(line.reduce((best, point, position) => Math.abs(point.x - x) < Math.abs(line[best].x - x) ? position : best, 0));
  };
  return <figure className="training-loss">
    <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} preserveAspectRatio="none" role="img" onPointerMove={follow} onPointerLeave={() => setChosen(null)}
      aria-label={t("training_loss_chart", number.format(firstLoss), number.format(firstStep), number.format(lastLoss), number.format(lastStep))}>
      <line className="training-loss-axis" x1={0} x2={WIDTH} y1={HEIGHT - MARGIN} y2={HEIGHT - MARGIN} />
      <polyline points={line.map(({ x, y }) => `${x},${y}`).join(" ")} />
      {chosen !== null && <line className="training-loss-cursor" x1={line[index].x} x2={line[index].x} y1={0} y2={HEIGHT} />}
    </svg>
    <p className="training-loss-value small">{t("training_loss_point", number.format(step), number.format(loss))}</p>
    <figcaption className="small">{t("training_loss_hint")}</figcaption>
  </figure>;
}

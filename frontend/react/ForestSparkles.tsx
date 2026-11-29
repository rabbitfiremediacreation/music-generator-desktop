import { useSyncExternalStore } from "react";
import { currentTheme, subscribeTheme } from "../desktop-theme";

// Positions in percentages keep the glints distributed across the responsive forest scene.
const glints = [
  [3, 12], [34, 9], [66, 6], [84, 12], [94, 5],
  [2, 34], [41, 27], [76, 23], [97, 37],
  [4, 60], [42, 55], [51, 64], [60, 59], [74, 52], [88, 62],
  [36, 92], [44, 83], [54, 75], [62, 86], [68, 70],
  [76, 81], [83, 71], [90, 91], [97, 78],
] as const;

export function ForestSparkles() {
  const theme = useSyncExternalStore(subscribeTheme, currentTheme);
  if (theme !== "fairy-forest") return null;

  return <div className="forest-sparkles" aria-hidden="true">
    {glints.map(([x, y], index) => <span key={x + "," + y} style={{
      left: `${x}%`, top: `${y}%`, animationDelay: `${-index * 0.79}s`,
    }} />)}
  </div>;
}

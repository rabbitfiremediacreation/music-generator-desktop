import { qualitySteps } from "./quality";

export function QualityMeter({ steps }: { steps: number }) {
  return <svg aria-hidden="true" width="18" height="14" viewBox="0 0 18 14" fill="currentColor">
    {Object.values(qualitySteps).map((level, index) => {
      const height = 4 + index * 2.5;
      return <rect key={level} x={index * 3.75} y={14 - height} width="2.75" height={height} rx=".7" opacity={steps >= level ? 1 : .22} />;
    })}
  </svg>;
}

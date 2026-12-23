import { useState } from "react";
import { AcemusicCppOptions, defaultOptions } from "./AcemusicCppOptions";
import { AdaptedWeights } from "./AdaptedWeights";
import { LabsDialog } from "./LabsDialog";

export function AcemusicCppDialog({ onClose }: { onClose: () => void }) {
  const [{ quantization, low_vram }, setOptions] = useState(defaultOptions);
  return <LabsDialog engine="labs_acemusic_cpp" variant={{ quantization }} options={{ acemusic_cpp: { low_vram } }} onClose={onClose}>
    <AdaptedWeights quantization={quantization} />
    <AcemusicCppOptions options={{ quantization, low_vram }} update={patch => setOptions(value => ({ ...value, ...patch }))} />
  </LabsDialog>;
}

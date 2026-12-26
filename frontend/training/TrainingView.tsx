import { useState } from "react";
import { DatasetList } from "./DatasetList";
import { DatasetView } from "./DatasetView";
import { useImports } from "./useImports";
import "./training.css";

/** The workspace area for training datasets. Imports go on while the user looks at something else. */
export function TrainingView({ active }: { active: boolean }) {
  const [dataset, setDataset] = useState<string | null>(null);
  const imports = useImports();
  return dataset
    ? <DatasetView key={dataset} id={dataset} active={active} imports={imports} onBack={() => setDataset(null)} />
    : <DatasetList onOpen={setDataset} />;
}

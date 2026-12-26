import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { backend } from "../backend";
import { queryKeys } from "../react/data";
import type { ModelSelection } from "../types";
import { readPreference, storePreference } from "../react/preferences";
import { bestModel, easyModels } from "./models";

const storageKey = "easy_model";

/** Easy keeps its own model choice and leaves the one of the advanced studio alone. */
export function useEasyModel(active: boolean, recommended: readonly ModelSelection[]) {
  const catalog = useQuery({ queryKey: queryKeys.models, queryFn: backend.modelCatalog, enabled: active });
  const [choice, setChoice] = useState(() => readPreference(storageKey, ""));
  const models = catalog.data ? easyModels(catalog.data, recommended) : [];
  const best = bestModel(models);
  const model = models.find(item => item.value === choice) ?? best;
  function choose(value: string) {
    setChoice(value);
    storePreference(storageKey, value);
  }
  return { catalog, models, best, model, choose };
}

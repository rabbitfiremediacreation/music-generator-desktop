import { useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import { creatorOptions, profileKey } from "../../creator-models";
import type { ModelSelection, Settings } from "../../types";

/** The usable models of one provider. The first choice of `wanted` that belongs to it is selected if it is usable. */
export function useProviderModels(provider: string, active: boolean, wanted: (ModelSelection | null | undefined)[], settings: Settings | undefined) {
  const catalog = useQuery({
    queryKey: ["models", "catalog"], queryFn: backend.modelCatalog, networkMode: "always", retry: false, enabled: active,
  });
  const preferred = [...wanted, settings?.model_profiles?.[provider], ...settings?.recommended_profiles ?? []]
    .find(selection => selection?.provider === provider) ?? undefined;
  const options = catalog.data
    ? creatorOptions({
      ...catalog.data, recommended_profiles: settings?.recommended_profiles ?? catalog.data.recommended_profiles,
      expert_mode: settings?.expert_mode ?? catalog.data.expert_mode,
    }, preferred).filter(option => option.selection.provider === provider)
    : [];
  const selection = (preferred && options.find(option => option.value === profileKey(preferred))?.selection) ?? options[0]?.selection;
  return { catalog: catalog.data, options, selection, loading: catalog.isPending, error: catalog.error, retry: catalog.refetch };
}

import { useIsMutating, useMutation, useMutationState, useQuery, useQueryClient } from "@tanstack/react-query";
import { backend } from "../../backend";
import { stemApi, stemError } from "../../stems";
import { FlashEngineRow } from "../../flash/FlashEngineRow";
import type { DownloadProgress } from "../../types";
import { useI18n } from "../i18n";
import { invalidateModels } from "../models/model-state";
import { useStemCatalog } from "../stems/data";
import { DemucsEngineRow } from "./DemucsEngineRow";
import { EngineTable } from "./EngineTable";

type EngineAction = { id: string } | { title: string } | { remove: string } | { stems: true; cuda?: boolean };

/** The publisher's Flash runtime needs its license first, so its own row installs it. */
const FLASH_RUNTIME = "flash-runtime";

export function EnginesSettings({ onOpenModels }: { onOpenModels: () => void }) {
  const { t } = useI18n(), client = useQueryClient();
  const packages = useQuery({ queryKey: ["engines"], queryFn: backend.enginePackages, networkMode: "always", retry: false });
  const stems = useStemCatalog();
  const progress = useQuery<DownloadProgress | null>({ queryKey: ["engines", "progress"], queryFn: async () => null, enabled: false }).data;
  const modelBusy = useIsMutating({ mutationKey: ["models"] }) > 0;
  const actions = useMutationState({
    filters: { mutationKey: ["models", "engines"], status: "pending" },
    select: mutation => mutation.state.variables as EngineAction | undefined,
  }).filter((action): action is EngineAction => !!action);
  const pending = actions.at(-1);
  const installingStems = actions.some(action => "stems" in action);
  const changingFiles = actions.some(action => "title" in action || "remove" in action);
  const installing = new Set(actions.flatMap(action => "id" in action ? [action.id] : []));
  const phase = progress?.phase ?? (installingStems ? "installing" : null);
  const change = useMutation({
    mutationKey: ["models", "engines"], networkMode: "always",
    async mutationFn(action: EngineAction) {
      if ("stems" in action) await stemApi.installEngine(action.cuda);
      else if ("remove" in action) await backend.removeEngine(action.remove);
      else await backend.installEngine(action);
    },
    onMutate: () => {
      cancel.reset();
      client.setQueryData(["engines", "progress"], null);
    },
    onSettled: async () => {
      await Promise.all([client.invalidateQueries({ queryKey: ["engines"] }), client.invalidateQueries({ queryKey: ["cuda"] }),
        client.invalidateQueries({ queryKey: ["stem-models"] }), invalidateModels(client)]);
    },
  });
  const cancel = useMutation({
    mutationFn: (action: EngineAction) => {
      if ("stems" in action) return stemApi.pause("engine");
      if ("id" in action) return backend.cancelTransfer("engines", action.id);
      return backend.cancelModelDownload();
    },
    networkMode: "always",
  });
  const failure = change.error && stemError(change.error, t);
  const cancelled = failure === "Operation cancelled";
  return <>
    <div className="engine-table-toolbar">
      <button type="button" className="sek" disabled={modelBusy || packages.isFetching || stems.isFetching}
        onClick={() => { void packages.refetch(); void stems.refetch(); void invalidateModels(client); }}>{t("engine_refresh")}</button>
      {packages.data?.some(engine => engine.bytes > 0) && <button type="button" className="sek" disabled={modelBusy} onClick={() => change.mutate({ title: t("engine_import") })}>{t("engine_import")}</button>}
    </div>
    {(packages.isPending || stems.isPending) && <p role="status">{t("desktop_checking")}</p>}
    {packages.error && <p role="alert" className="setup-error">{packages.error.message}</p>}
    {stems.error && <p role="alert" className="setup-error">{t("stem_engine")} · {stemError(stems.error, t)}</p>}
    {packages.data?.length === 0 && !stems.isPending && !stems.data?.platform_supported && <p role="status">{t("engine_package_unavailable")}</p>}
    {(packages.data || stems.data) && <EngineTable packages={packages.data?.filter(engine => engine.id !== FLASH_RUNTIME) ?? []} busy={modelBusy}
      installing={installing} installBlocked={changingFiles}
      onInstall={id => change.mutate({ id })} onRemove={id => change.mutate({ remove: id })}>
      {stems.data && <DemucsEngineRow catalog={stems.data} busy={changingFiles || installingStems || installing.has("pytorch")} installing={installingStems}
        onInstall={cuda => change.mutate({ stems: true, cuda })} />}
      <FlashEngineRow onOpenModels={onOpenModels} />
    </EngineTable>}
    {pending && ("remove" in pending ? <p className="small" role="status">{t("engine_removing")}</p> : <div>
        <progress max={progress?.total || 1} value={progress?.total ? progress.downloaded : undefined} aria-label={t("picker_download")} />
        <p className="small" role="status">{t(phase === "installing" ? "engine_installing" : phase ? `desktop_${phase}` : "desktop_checking")}</p>
        <button type="button" className="sek" disabled={cancel.isPending || progress?.phase === "installing"} onClick={() => cancel.mutate(pending)}>{t("cancel")}</button>
    </div>)}
    {failure && <p role={cancelled ? "status" : "alert"} className="setup-error">{cancelled ? t("engine_cancelled") : failure}</p>}
    {cancel.error && <p role="alert" className="setup-error">{stemError(cancel.error, t)}</p>}
  </>;
}

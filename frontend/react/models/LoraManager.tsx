import { useState } from "react";
import { useMutation, useMutationState, useQueryClient } from "@tanstack/react-query";
import { confirm } from "@tauri-apps/plugin-dialog";
import { backend } from "../../backend";
import { FlashLoras } from "../../flash/FlashLoras";
import { FLASH_PROVIDER } from "../../flash/profile";
import type { LoraAdapter, LoraSource, ModelCatalog, ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { loraError, loraFamily, loraName } from "./lora-labels";
import { LoraImport } from "./LoraImport";
import { LoraSearch } from "./LoraSearch";
import { LoraSuggestions } from "./LoraSuggestions";
import { ModelDownloadProgress } from "./ModelDownloadProgress";
import { invalidateModels } from "./model-state";
import "./lora-i18n";

/** The app can tell from their files which of these models own LoRAs belong to. */
const importProviders = ["ace-step", "stable-audio-3"];
const installKey = ["models", "lora-install"] as const;
type LoraDownload = { id: string; name: string; selection: ModelSelection } &
  ({ source: LoraSource } | { catalogId: string; entryId: string });

interface Props { catalog: ModelCatalog; selection: ModelSelection; disabled: boolean }

/** Flash only takes the user's own files. Every other model offers a catalog and a search, and some also take own files. */
export function LoraManager(props: Props) {
  return props.selection.provider === FLASH_PROVIDER
    ? <details className="model-picker-disclosure">
      <summary>LoRA</summary>
      <FlashLoras adapters={props.catalog.loras ?? []} disabled={props.disabled} />
    </details>
    : <HubLoraManager {...props} />;
}

function HubLoraManager({ catalog, selection, disabled }: Props) {
  const { t, language } = useI18n();
  const client = useQueryClient();
  const [open, setOpen] = useState(false);
  const family = loraFamily(catalog, selection);
  const supported = selection.provider === "ace-step" || !!family;
  const selectionKey = JSON.stringify([selection.provider, family, selection.synthesis, selection.language, catalog.expert_mode]);
  const belongs = ({ base }: LoraAdapter) => selection.provider === "ace-step" ? Boolean(base?.startsWith("acestep-v15-")) : Boolean(family) && base === family;
  const installed = (catalog.loras ?? []).filter(belongs);
  const pending = useMutationState({
    filters: { mutationKey: installKey, exact: true, status: "pending" },
    select: mutation => mutation.state.variables as LoraDownload | undefined,
  });
  const cancel = useMutation({ mutationFn: (id: string) => backend.cancelTransfer("lora", id), networkMode: "always" });
  const install = useMutation({
    mutationKey: installKey, networkMode: "always",
    mutationFn: (download: LoraDownload) => "source" in download
      ? backend.installLora(download.selection, download.source)
      : backend.installCuratedLora(download.selection, download.catalogId, download.entryId),
    onMutate: () => {
      if (remove.isError) remove.reset();
      cancel.reset();
      client.setQueryData(["models", "lora-progress"], null);
    },
    onSettled: () => invalidateModels(client),
  });
  const remove = useMutation({
    mutationKey: ["models", "lora-remove"], networkMode: "always",
    onMutate: () => {
      if (install.isError) install.reset();
      cancel.reset();
    },
    mutationFn: async (adapter: LoraAdapter) => {
      if (await confirm(`${t("model_remove_confirm")}\n\n${loraName(adapter)}`, { kind: "warning", title: t("model_remove") })) {
        await backend.removeLora(adapter.id);
      }
    },
    onSettled: () => invalidateModels(client),
  });
  const transfer = install.isPending ? install.variables : pending.at(-1);
  const failure = install.error || remove.error || cancel.error;
  const busy = disabled || !!transfer || remove.isPending;

  return <>
    {supported && <details className="model-picker-disclosure" open={open} onToggle={event => setOpen(event.currentTarget.open)}>
      <summary>LoRA</summary>
      {open && <div className="lora-panel" key={selectionKey}>
        <LoraSuggestions selection={selection} family={family} expertMode={catalog.expert_mode} installed={new Set(installed.map(item => item.id))} disabled={busy}
          onInstall={(catalogId, item) => install.mutate({ id: item.app_adapter_id, name: item.name, selection, catalogId, entryId: item.entry_id })} />
        <LoraSearch selection={selection} installed={installed} disabled={disabled} installDisabled={busy} onRemove={adapter => remove.mutate(adapter)}
          onInstall={adapter => install.mutate({ id: adapter.id, name: loraName(adapter), selection, source: adapter.source })} />
        {importProviders.includes(selection.provider) && <section className="lora-section" aria-label={t("lora_own_title")}>
          <h5>{t("lora_own_title")}</h5>
          <p className="small">{t("lora_own_hint")}</p>
          <LoraImport belongs={belongs} disabled={busy} />
        </section>}
      </div>}
    </details>}
    {transfer && <section className="model-download-card lora-transfer" aria-label={t("lora_downloading", transfer.name)}>
      <p className="small" role="status">{t("lora_downloading", transfer.name)}</p>
      <ModelDownloadProgress busy source="lora-progress" />
      <button type="button" className="sek" disabled={cancel.isPending} onClick={() => cancel.mutate(transfer.id)}>{t("picker_cancel_download")}</button>
    </section>}
    {failure?.message === "Operation cancelled"
      ? <p className="small" role="status">{t("cancelled")}</p>
      : failure && <p className="setup-error" role="alert">{loraError(failure, language)}</p>}
  </>;
}

import { useIsMutating, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { confirm } from "@tauri-apps/plugin-dialog";
import { backend } from "../../backend";
import { nativeProfileFamily } from "../../model-browser";
import { installedModels, installedSelection, needsVerification, type InstalledModel, type ModelInventorySection } from "../../installed-models";
import { modelPurpose, modelPurposes } from "../../model-guidance";
import { modelErrorText } from "../../expert-mode";
import { modelName, modelProfile, modelRoleLabel, profileModels } from "../../model-options";
import type { ModelCatalog, ModelSelection, ModelTarget } from "../../types";
import { useI18n } from "../i18n";
import type { ModelManagerProps } from "./ModelManager";
import { ModelDownloadProgress } from "./ModelDownloadProgress";
import { invalidateModels, useModelVerification, useTitleModelDownload } from "./model-state";
import { TitleModelCard } from "./TitleModelCard";
import { VisionModelCard } from "./VisionModelCard";

export function InstalledModels({ section, active, expertMode, manager, adding = false, onAdd }: {
  section: ModelInventorySection; active: boolean; expertMode: boolean;
  manager: ModelManagerProps; adding?: boolean; onAdd?: () => void;
}) {
  const { t, language } = useI18n();
  const client = useQueryClient();
  const query = useQuery({ queryKey: ["models", "catalog"], queryFn: backend.modelCatalog, enabled: active, networkMode: "always", retry: false, staleTime: 0 });
  const busy = useIsMutating({ mutationKey: ["models"] }) > 0;
  const downloading = useIsMutating({
    predicate: ({ options }) => options.mutationKey?.[0] === "models" &&
      ["install", "title-download", "verify"].includes(String(options.mutationKey[1])),
  }) > 0;
  const verifying = useIsMutating({ mutationKey: ["models", "verify"] }) > 0;
  const verify = useModelVerification();
  const activate = useMutation({
    mutationKey: ["models", "activate"], networkMode: "always", retry: false,
    mutationFn: ({ next }: { next: ModelSelection; before: number }) => backend.selectModels(next),
    onSuccess: async (selected, { before }) => { manager.onUse(selected, before); await invalidateModels(client); },
  });
  const cancel = useMutation({
    mutationFn: () => verifying ? backend.cancelTransfer("models", "verify") : backend.cancelModelDownload(), networkMode: "always",
  });
  const remove = useMutation({
    mutationKey: ["models", "remove"], networkMode: "always", retry: false,
    mutationFn: async ({ target, name }: { target: ModelTarget; name: string }) => {
      if (!await confirm(`${t("model_remove_confirm")}\n\n${name}`, {
        kind: "warning", title: t("model_remove"), okLabel: t("model_remove"), cancelLabel: t("cancel"),
      })) return;
      try { await backend.removeModel(target); }
      finally { await invalidateModels(client); }
    },
  });
  const catalog = query.data ? { ...query.data, expert_mode: expertMode } : undefined;
  const inventory = catalog ? installedModels(catalog, section) : undefined;
  const label = section === "music" ? "models_music" : "models_llm_embeddings";
  const heading = `installedModelsHeading-${section}`;
  const current = manager.currentSelection ?? catalog?.selection;
  const activeFixed = current && catalog && modelProfile(catalog, current);
  /** Find the first profile of a row that the given catalog state lets the user activate. */
  function usableSelection(state: ModelCatalog, { file, profiles }: InstalledModel) {
    return current && (profiles ?? [undefined]).map(bundle => installedSelection(state, file, current, bundle)).find(Boolean);
  }
  const expertRows = new Set(catalog && !expertMode ? inventory?.rows.filter(row =>
    !usableSelection(catalog, row) && usableSelection({ ...catalog, expert_mode: true }, row)) : []);
  const activeFiles = catalog ? new Set(profileModels(catalog, catalog.selection).map(model => model.file)) : undefined;
  const bytes = (value: number) => `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value / 1024 ** 3)} GiB`;
  const title = useTitleModelDownload();
  const failure = [verify, remove, activate, cancel, title].map(({ error }) => error).find(error => error && error.message !== "Operation cancelled");
  /** Start an action without the message of an earlier one. */
  function start(action: () => void) {
    [verify, remove, activate, cancel, title].forEach(mutation => { if (mutation.isError) mutation.reset(); });
    action();
  }
  return <section className="installed-models" aria-labelledby={heading}>
    <div className="installed-models-heading"><div><h4 id={heading}>{t("models_installed_title")} {inventory && <span>{inventory.rows.length}</span>}</h4>
      {inventory && <p className="small">{t("models_total_size")}: {bytes(inventory.totalBytes)}</p>}
    </div>{onAdd && <button type="button" className="aktion" disabled={manager.disabled || remove.isPending || verifying} onClick={onAdd}><span aria-hidden="true">＋ </span>{t("models_add")}</button>}</div>
    {query.isPending && <p role="status" className="small">{t("desktop_checking")}</p>}
    {query.error && <div><p role="alert" className="setup-error">{modelErrorText(query.error, t)}</p><button type="button" className="sek" onClick={() => void query.refetch()}>{t("settings_retry")}</button></div>}
    {catalog && inventory && (inventory.rows.length ? <div className="installed-models-category">
      <h5 id={label}>{t(label)}</h5>
      <div className="settings-inventory-table installed-models-table"><table aria-labelledby={label}>
        <thead><tr><th>{t("picker_title")}</th><th>{t("browser_precision")}</th><th>{t("browser_size")}</th><th><span className="sr-only">{t("model_actions")}</span></th></tr></thead>
        <tbody>{inventory.rows.map(model => {
          const selected = model.profiles ? !!activeFixed && model.profiles.includes(activeFixed) : !!current && (model.file === current.synthesis || model.file === current.language || model.file === (activeFixed && activeFixed.files[0]));
          const next = usableSelection(catalog, model);
          const vision = model.role === "vision";
          const source = model.profile?.selection ?? (model.role === "synthesis" && model.provider ? { provider: model.provider, synthesis: model.file } : undefined);
          const role = source ? modelPurposes[modelPurpose(source)].label : modelRoleLabel(model.role);
          const name = vision ? "Qwen3-VL 2B" : model.profile?.name ?? modelName(model.file);
          const family = model.profile && nativeProfileFamily(model.profile);
          const hasVariants = family && (catalog.profiles ?? []).filter(item => nativeProfileFamily(item) === family).length > 1;
          const variantName = hasVariants && model.precision ? `${name} · ${model.precision}` : name;
          const protectedModel = selected || activeFiles?.has(model.file);
          const target: ModelTarget = vision ? { kind: "vision" } : model.profile ? { kind: "profile", selection: model.profile.selection } : { kind: "file", file: model.file };
          const status = model.complete === false ? "picker_missing" : model.verified ? "picker_installed" : "picker_verify";
          return <tr key={model.profile ? JSON.stringify(model.profile.selection) : model.file}><td><span className="settings-inventory-name" title={model.files?.join("\n") ?? model.file}>{name} {(selected || (vision && catalog.vision_model?.enabled)) && <span className="installed-active">{t("browser_active")}</span>}</span>
            <span className="small">{t(role)} · {t(status)}</span>
            {expertRows.has(model) && <span className="small">{t("expert_mode_locked")}</span>}</td>
            <td><code>{model.precision}</code></td><td>{bytes(model.estimated_bytes)}</td>
            <td><div className="settings-inventory-actions">
              {next && !selected && <button type="button" className="sek" disabled={activate.isPending || manager.disabled} onClick={() => start(() => activate.mutate({ next, before: manager.selectionRevision }))}>{t("picker_use")}</button>}
              {needsVerification(model) && <button type="button" className="sek" aria-label={`${t("model_verify")} · ${variantName}`} disabled={busy || manager.disabled} onClick={() => start(() => verify.mutate(target))}>{t("model_verify")}</button>}
              <span title={protectedModel ? t("model_remove_active") : undefined}>
                <button type="button" className="sek danger" aria-label={`${t("model_remove")} · ${variantName}`} disabled={protectedModel || busy || manager.disabled} onClick={() => start(() => remove.mutate({ target, name: variantName }))}>{t("model_remove")}</button>
              </span>
            </div></td>
          </tr>;
        })}</tbody>
      </table></div>
      {expertRows.size > 0 && manager.onOpenSettings && <div role="status"><p className="small">{t("expert_mode_required")}</p><button type="button" className="sek" onClick={manager.onOpenSettings}>{t("expert_settings")}</button></div>}
    </div> : <p className="installed-models-empty">{t(onAdd ? "models_installed_empty" : "models_category_empty")}</p>)}
    {section === "text" && catalog && <VisionModelCard catalog={catalog} disabled={manager.disabled} />}
    {section === "text" && catalog && !catalog.title_model.verified && <TitleModelCard catalog={catalog} disabled={busy || !!manager.disabled} onDownload={() => start(() => title.mutate())} />}
    {!adding && downloading && <div className="installed-models-progress"><ModelDownloadProgress busy label={verifying ? t("model_verify") : undefined} /><button type="button" className="sek" disabled={cancel.isPending} onClick={() => cancel.mutate()}>{t(verifying ? "provider_cancel_verification" : "picker_cancel_download")}</button></div>}
    {failure && <p role="alert" className="setup-error">{modelErrorText(failure, t)}</p>}
  </section>;
}

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { backend } from "../../backend";
import { pathErrorText } from "../../path-dialogs";
import type { ImportProgress } from "../../types";
import { queryKeys } from "../data";
import { useI18n } from "../i18n";
import { Dialog } from "../ui";

/** Let the user move the managed models into `target` or only point the app at it. */
export function ModelsFolderDialog({ target, onClose, onChanged }: { target: string; onClose: () => void; onChanged: (folder: string) => void }) {
  const { t, language } = useI18n();
  const client = useQueryClient();
  const preview = useQuery({
    queryKey: ["models-folder", "preview", target], queryFn: () => backend.previewModelsFolder(target),
    retry: false, networkMode: "always", gcTime: 0,
  });
  const progress = useQuery<ImportProgress | null>({ queryKey: ["models-folder", "progress"], queryFn: async () => null, enabled: false }).data;
  const change = useMutation({
    mutationKey: ["models", "folder"], retry: false, networkMode: "always",
    mutationFn: (moveModels: boolean) => backend.changeModelsFolder(target, moveModels),
    onSuccess: async settings => {
      onChanged(settings.models_dir);
      await Promise.all([queryKeys.settings, queryKeys.models].map(queryKey => client.invalidateQueries({ queryKey })));
      onClose();
    },
  });
  const bytes = (value: number) => `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value / 1024 ** 3)} GiB`;
  const data = preview.data;
  const busy = change.isPending;
  const percent = progress?.total_bytes ? progress.copied_bytes / progress.total_bytes : undefined;
  return <Dialog open title={t("models_folder_title")} onClose={onClose} busy={busy}>
    <h2>{t("models_folder_title")}</h2>
    <p><code>{target}</code></p>
    {preview.isPending && <p role="status">{t("desktop_checking")}</p>}
    {preview.error && <p role="alert" className="err">{failureText(preview.error, t)}</p>}
    {data && <>
      <p>{data.files ? t("models_folder_files", data.files, bytes(data.bytes)) : t("models_folder_none")}</p>
      {data.existing > 0 && <p className="small">{t("models_folder_existing", data.existing)}</p>}
      {data.copy_required && data.free_bytes != null && <p className="small">{t("models_folder_copy", bytes(data.free_bytes))}</p>}
      {!data.can_move && <p className="small err">{t("models_folder_space")}</p>}
      <p className="small">{t("models_folder_switch_hint")}</p>
    </>}
    {busy && <div><progress max={1} value={percent} aria-label={t("models_folder_moving")} /><p role="status">{t("models_folder_moving")}</p></div>}
    {change.error && <p role="alert" className="err">{failureText(change.error, t)}</p>}
    <div className="settings-actions">
      <button type="button" className="aktion" disabled={busy || !data?.can_move || !data.files} onClick={() => change.mutate(true)}>{t("models_folder_move")}</button>
      <button type="button" className="sek" disabled={busy || !data} onClick={() => change.mutate(false)}>{t("models_folder_switch")}</button>
      <button type="button" className="sek" onClick={() => busy ? void backend.cancelSetup() : onClose()}>{t("cancel")}</button>
    </div>
  </Dialog>;
}

function failureText(error: unknown, t: (key: string) => string): string {
  const message = error instanceof Error ? error.message : String(error);
  return message.startsWith("models_folder_") ? t(message) : pathErrorText(error);
}
